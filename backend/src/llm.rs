use crate::conf;
use crate::rate_limiter::RateLimiter;
use futures::StreamExt;
use reqwest::Client;
use std::error::Error;

pub struct Llm {
    client: Client,
    conf: conf::LlmsConfig,
    rate_limiter: RateLimiter,
}

impl Llm {
    pub fn new(conf: conf::LlmsConfig) -> Self {
        let rate_limiter = RateLimiter::new(10, 50); // 10 per minute, 50 per day
        Self {
            client: Client::new(),
            conf: conf.clone(),
            rate_limiter,
        }
    }

    pub async fn get_chat(
        &self,
        user_id: i32,
        messages: Vec<serde_json::Value>,
    ) -> Result<String, Box<dyn Error>> {
        // Check rate limits before processing
        self.rate_limiter.check_rate_limit(user_id)?;

        // TODO: support multiple llms
        let llm_conf = &self.conf.llms[0];
        let mut req = self
            .client
            .post(&llm_conf.api_url)
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "model": &llm_conf.name,
                "messages": messages,
            }));
        if let Some(api_key) = &llm_conf.api_key {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }
        let resp = req.send().await?.json::<serde_json::Value>().await?;
        let res_text = resp["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("content field is None")?
            .to_string();
        Ok(res_text)
    }

    /// Stream chat completions and invoke `on_delta` for each content chunk.
    /// This uses DashScope/OpenAI-compatible SSE streaming with `stream: true`.
    pub async fn stream_chat<F>(
        &self,
        user_id: i32,
        messages: Vec<serde_json::Value>,
        mut on_delta: F,
    ) -> Result<(), Box<dyn Error>>
    where
        F: FnMut(&str),
    {
        // Check rate limits before processing
        self.rate_limiter.check_rate_limit(user_id)?;

        let llm_conf = &self.conf.llms[0];
        let mut req = self
            .client
            .post(&llm_conf.api_url)
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "model": &llm_conf.name,
                "messages": messages,
                "extra_body": {"enable_thinking": true},
                "stream": true,
                "stream_options": { "include_usage": true },
            }));
        if let Some(api_key) = &llm_conf.api_key {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }

        let resp = req.send().await?;
        let mut stream = resp.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            let text = String::from_utf8_lossy(&chunk);

            for line in text.split('\n') {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                if !line.starts_with("data:") {
                    continue;
                }
                let data = line.trim_start_matches("data:").trim();
                if data == "[DONE]" {
                    return Ok(());
                }

                let v: serde_json::Value = match serde_json::from_str(data) {
                    Ok(v) => v,
                    Err(_) => continue,
                };

                if let Some(content) = v["choices"]
                    .get(0)
                    .and_then(|c| c.get("delta"))
                    .and_then(|d| d.get("content"))
                    .and_then(|c| c.as_str())
                {
                    on_delta(content);
                }
            }
        }

        Ok(())
    }

    pub fn get_rate_limiter(&self) -> &RateLimiter {
        &self.rate_limiter
    }
}
