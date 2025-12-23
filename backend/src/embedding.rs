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
            conf: conf.clone(),
        }
    }
    pub async fn get_embedding(&self, text: &str) -> Result<Vec<f32>, Box<dyn Error>> {
        let resp = self
            .client
            .post(&self.conf.api_url)
            .json(&serde_json::json!({
                "text": text,
            }))
            .send()
            .await?;
        let resp = resp.json::<Vec<Vec<f32>>>().await?;
        let embedding = resp[0].to_vec();
        Ok(embedding)
    }
}
