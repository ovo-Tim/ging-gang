use crate::conf;
use reqwest::Client;
use std::error::Error;

pub struct EmbeddingModel {
    client: Client,
    conf: conf::EmbeddingModelConfig,
}

impl EmbeddingModel {
    pub fn new(conf: conf::EmbeddingModelConfig) -> Self {
        Self {
            client: Client::new(),
            conf,
        }
    }
    pub async fn get_embedding(&self, text: &str) -> Result<Vec<f32>, Box<dyn Error>> {
        // Ensure the URL has a protocol
        let url = if self.conf.api_url.starts_with("http://")
            || self.conf.api_url.starts_with("https://")
        {
            self.conf.api_url.clone()
        } else {
            // Default to http:// if no protocol is specified
            format!("http://{}", self.conf.api_url)
        };

        let resp = self
            .client
            .post(&url)
            .json(&serde_json::json!({
                "inputs": text,
            }))
            .send()
            .await
            .map_err(|e| format!("Failed to send request to embedding API at {}: {}", url, e))?;

        // Check HTTP status
        let status = resp.status();
        if !status.is_success() {
            let status_text = resp
                .text()
                .await
                .unwrap_or_else(|_| "Unable to read error body".to_string());
            return Err(format!(
                "Embedding API returned error status {}: {}",
                status, status_text
            )
            .into());
        }

        let resp = resp
            .json::<Vec<Vec<f32>>>()
            .await
            .map_err(|e| format!("Failed to parse embedding response: {}", e))?;

        if resp.is_empty() {
            return Err("Embedding API returned empty response".into());
        }

        let embedding = resp[0].clone();
        Ok(embedding)
    }
}
