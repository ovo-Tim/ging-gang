use crate::conf;
use crate::state::State;
use crate::traits::db_traits::DBTraits;
use std::error::Error;
use std::fs;

pub struct GetUserDescription {
    prompt: String,
}

pub enum GetUserDescriptionState {
    Chatting(String),
    Finished,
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
        state: &State,
    ) -> Result<GetUserDescriptionState, Box<dyn Error>> {
        // Only add the system prompt if chat_history is empty
        let mut messages = if chat_history.is_empty() {
            vec![serde_json::json!({
                "role": "system",
                "content": self.prompt,
            })]
        } else {
            Vec::with_capacity(chat_history.len())
        };
        messages.extend(chat_history);

        let resp = state.llm.get_chat(messages).await?;

        // If the model has not signaled the end of the interaction yet,
        // just return the latest assistant message to continue chatting.
        if !resp.contains("<interaction_ends/>") {
            return Ok(GetUserDescriptionState::Chatting(resp));
        }

        // When the interaction is finished, parse the four sections and persist them.
        let (overall, personality, hobbies, profession_interests) =
            parse_description_sections(&resp)?;

        state
            .db
            .set_user_description(
                user_id,
                overall.trim(),
                personality.trim(),
                hobbies.trim(),
                profession_interests.trim(),
            )
            .await?;

        // Generate and persist embeddings for each description section.
        let main_embedding = state
            .embedding_model
            .get_embedding(overall.trim())
            .await?;
        let personality_embedding = state
            .embedding_model
            .get_embedding(personality.trim())
            .await?;
        let hobbies_embedding = state
            .embedding_model
            .get_embedding(hobbies.trim())
            .await?;
        let profession_embedding = state
            .embedding_model
            .get_embedding(profession_interests.trim())
            .await?;

        state
            .db
            .set_user_main_vector(user_id, &main_embedding)
            .await?;

        state
            .db
            .set_user_other_vectors(
                user_id,
                &personality_embedding,
                &hobbies_embedding,
                &profession_embedding,
            )
            .await?;

        Ok(GetUserDescriptionState::Finished)
    }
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
