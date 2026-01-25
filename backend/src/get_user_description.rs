use crate::conf;
use crate::state::{State, UserDescriptionStreamState};
use crate::traits::db_traits::DBTraits;
use std::error::Error;
use std::fs;
use std::sync::Arc;
use tracing::warn;

pub struct GetUserDescription {
    prompt: String,
}

pub enum GetUserDescriptionState {
    Outputting(String),
    Finished(String),
}

impl GetUserDescription {
    pub fn new(conf: &conf::GetUserDescriptionConfig) -> Self {
        let prompt = fs::read_to_string(&conf.prompt_path).unwrap();
        Self { prompt }
    }

    /// Basically, it's a chat function, but it will check if there is `<interaction_ends/>` flag. If so, it will store the result into database and return the finished state.
    /// Return formart:
    /// ```
    /// [Overall]
    /// ...
    /// [Personality]
    /// ...
    /// [Hobbies]
    /// ...
    /// [Profession Interests]
    /// ...
    /// ```
    pub async fn get_description(
        &self,
        user_id: i32,
        chat_history: Vec<serde_json::Value>,
        state: Arc<State>,
    ) -> Result<GetUserDescriptionState, Box<dyn Error>> {
        // 1. If there is an existing streaming job for this user, just return its current state.
        if let Some(stream_state) = {
            let guard = state.user_description_streams.lock().unwrap();
            guard.get(&user_id).cloned()
        } {
            if stream_state.finished {
                // Optionally remove the finished stream state so a new description can be started.
                let content = stream_state.content.clone();
                {
                    let mut guard = state.user_description_streams.lock().unwrap();
                    guard.remove(&user_id);
                }
                // If content contains <interaction_ends/>, return the Chinese message instead
                if content.contains("<interaction_ends/>") {
                    return Ok(GetUserDescriptionState::Finished(
                        "您的信息已录入".to_string(),
                    ));
                }
                return Ok(GetUserDescriptionState::Finished(content));
            } else {
                let content = stream_state.content.clone();
                // If content contains <interaction_ends/>, return the Chinese message instead
                if content.contains("<interaction_ends/>") {
                    return Ok(GetUserDescriptionState::Outputting(
                        "您的信息已录入".to_string(),
                    ));
                }
                return Ok(GetUserDescriptionState::Outputting(content));
            }
        }

        // 2. No existing stream: start a new streaming job in the background.
        // Always prepend the system prompt, unless it's already present in the chat history.
        let mut messages = Vec::with_capacity(chat_history.len() + 1);

        // Check if the first message is already a system message
        let has_system_prompt = chat_history
            .first()
            .and_then(|m| m.get("role"))
            .and_then(|r| r.as_str())
            .map(|r| r == "system")
            .unwrap_or(false);

        // Add system prompt if not already present
        if !has_system_prompt {
            messages.push(serde_json::json!({
                "role": "system",
                "content": self.prompt,
            }));
        }

        messages.extend(chat_history);

        {
            let mut guard = state.user_description_streams.lock().unwrap();
            guard.insert(
                user_id,
                UserDescriptionStreamState {
                    content: String::new(),
                    finished: false,
                },
            );
        }

        let state_clone = Arc::clone(&state);
        tokio::spawn(async move {
            // Stream tokens into the shared state.
            if let Err(e) = state_clone
                .llm
                .stream_chat(user_id, messages, {
                    let streams = Arc::clone(&state_clone.user_description_streams);
                    move |delta: &str| {
                        let mut guard = streams.lock().unwrap();
                        if let Some(entry) = guard.get_mut(&user_id) {
                            entry.content.push_str(delta);
                        }
                    }
                })
                .await
            {
                warn!(
                    "Streaming error in get_user_description for user {}: {}",
                    user_id, e
                );
            }

            // Mark as finished regardless of success or failure.
            {
                let mut guard = state_clone.user_description_streams.lock().unwrap();
                if let Some(entry) = guard.get_mut(&user_id) {
                    entry.finished = true;
                }
            }

            // After streaming completes, try to persist the description and embeddings.
            let full_text = {
                let guard = state_clone.user_description_streams.lock().unwrap();
                guard
                    .get(&user_id)
                    .map(|e| e.content.clone())
                    .unwrap_or_default()
            };

            if full_text.is_empty() {
                return;
            }

            // Only parse if we find the "<interaction_ends/>" flag
            if !full_text.contains("<interaction_ends/>") {
                return;
            }

            if let Err(e) =
                persist_description_and_embeddings(user_id, &full_text, &state_clone).await
            {
                warn!(
                    "Failed to persist description/embeddings for user {}: {}",
                    user_id, e
                );
            }
        });

        // Immediately return an Outputting state; frontend can poll for updates.
        Ok(GetUserDescriptionState::Outputting(String::new()))
    }
}

pub async fn persist_description_and_embeddings(
    user_id: i32,
    resp: &str,
    state: &State,
) -> Result<(), Box<dyn Error>> {
    // When the interaction is finished, parse the four sections and persist them.
    let (overall, personality, hobbies, profession_interests) = parse_description_sections(resp)?;

    let overall_trimmed = overall.trim();
    let personality_trimmed = personality.trim();
    let hobbies_trimmed = hobbies.trim();
    let profession_interests_trimmed = profession_interests.trim();

    // Validate that we have at least some content
    if overall_trimmed.is_empty() {
        return Err("Overall description is empty after parsing".into());
    }

    state
        .db
        .set_user_description(
            user_id,
            overall_trimmed,
            personality_trimmed,
            hobbies_trimmed,
            profession_interests_trimmed,
        )
        .await
        .map_err(|e| format!("Failed to set user description: {}", e))?;

    // Generate and persist embeddings for each description section.
    // Use a placeholder for empty sections to avoid API errors
    const EXPECTED_DIMENSION: usize = 1024;

    let main_embedding = state
        .embedding_model
        .get_embedding(overall_trimmed)
        .await
        .map_err(|e| format!("Failed to get embedding for overall: {}", e))?;

    if main_embedding.len() != EXPECTED_DIMENSION {
        return Err(format!(
            "Main embedding has wrong dimension: expected {}, got {}",
            EXPECTED_DIMENSION,
            main_embedding.len()
        )
        .into());
    }

    let personality_embedding = if personality_trimmed.is_empty() {
        vec![0.0; EXPECTED_DIMENSION] // Use zero vector for empty sections
    } else {
        state
            .embedding_model
            .get_embedding(personality_trimmed)
            .await
            .map_err(|e| format!("Failed to get embedding for personality: {}", e))?
    };

    if personality_embedding.len() != EXPECTED_DIMENSION {
        return Err(format!(
            "Personality embedding has wrong dimension: expected {}, got {}",
            EXPECTED_DIMENSION,
            personality_embedding.len()
        )
        .into());
    }

    let hobbies_embedding = if hobbies_trimmed.is_empty() {
        vec![0.0; EXPECTED_DIMENSION]
    } else {
        state
            .embedding_model
            .get_embedding(hobbies_trimmed)
            .await
            .map_err(|e| format!("Failed to get embedding for hobbies: {}", e))?
    };

    if hobbies_embedding.len() != EXPECTED_DIMENSION {
        return Err(format!(
            "Hobbies embedding has wrong dimension: expected {}, got {}",
            EXPECTED_DIMENSION,
            hobbies_embedding.len()
        )
        .into());
    }

    let profession_embedding = if profession_interests_trimmed.is_empty() {
        vec![0.0; EXPECTED_DIMENSION]
    } else {
        state
            .embedding_model
            .get_embedding(profession_interests_trimmed)
            .await
            .map_err(|e| format!("Failed to get embedding for profession interests: {}", e))?
    };

    if profession_embedding.len() != EXPECTED_DIMENSION {
        return Err(format!(
            "Profession interests embedding has wrong dimension: expected {}, got {}",
            EXPECTED_DIMENSION,
            profession_embedding.len()
        )
        .into());
    }

    state
        .db
        .set_user_main_vector(user_id, &main_embedding)
        .await
        .map_err(|e| format!("Failed to set user main vector: {}", e))?;

    state
        .db
        .set_user_other_vectors(
            user_id,
            &personality_embedding,
            &hobbies_embedding,
            &profession_embedding,
        )
        .await
        .map_err(|e| format!("Failed to set user other vectors: {}", e))?;

    Ok(())
}

fn parse_section<'a>(
    text: &'a str,
    header: &str,
    next_headers: &[&str],
) -> Result<String, Box<dyn Error>> {
    let start = text
        .find(header)
        .ok_or_else(|| format!("missing section header: {}", header))?;
    let mut section_start = start + header.len();

    // Skip leading whitespace/newlines after the header
    let bytes = text.as_bytes();
    while section_start < text.len() {
        let b = bytes[section_start];
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            section_start += 1;
        } else {
            break;
        }
    }

    // Find the earliest occurrence of any subsequent header after this one
    let mut section_end = text.len();
    for &h in next_headers {
        if let Some(idx) = text[section_start..].find(h) {
            let candidate = section_start + idx;
            if candidate < section_end {
                section_end = candidate;
            }
        }
    }

    let raw = &text[section_start..section_end];
    Ok(raw.trim().to_string().into())
}

fn parse_description_sections(
    text: &str,
) -> Result<(String, String, String, String), Box<dyn Error>> {
    let overall = parse_section(
        text,
        "[Overall]",
        &["[Personality]", "[Hobbies]", "[Professional Interests]"],
    )?;
    let personality = parse_section(
        text,
        "[Personality]",
        &["[Hobbies]", "[Professional Interests]"],
    )?;
    let hobbies = parse_section(text, "[Hobbies]", &["[Professional Interests]"])?;
    let profession_interests = parse_section(text, "[Professional Interests]", &[])?;

    Ok((overall, personality, hobbies, profession_interests))
}
