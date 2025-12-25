use crate::conf;
use reqwest::Client;
use std::error::Error;

pub struct Llm {
    client: Client,
    conf: conf::LlmsConfig,
}

impl Llm {
    pub fn new(conf: conf::LlmsConfig) -> Self {
        Self {
            client: Client::new(),
            conf: conf.clone(),
        }
    }

    pub async fn get_chat(&self, prompt: &str) -> Result<String, Box<dyn Error>> {
        // TODO: support multiple llms
        let llm_conf = &self.conf.llms[0];
        let mut req = self
            .client
            .post(&llm_conf.api_url)
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "model": &llm_conf.name,
                "messages": vec![serde_json::json!({
                    "role": "user",
                    "content": prompt,
                })],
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
}

#[cfg(test)]
mod tests {
    use crate::conf;
    use crate::llm::Llm;

    #[tokio::test]
    async fn test_get_chat() {
        let llm_conf = conf::LlmConf {
            name: "qwen-flash".to_string(),
            api_url: "https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions"
                .to_string(),
            api_key: Some("sk-bd83f9df6ce14c86bfba033a92ce646f".to_string()),
        };
        let llm = Llm::new(conf::LlmsConfig {
            llms: vec![llm_conf],
        });
        let resp = llm.get_chat("你好").await.unwrap();
        println!("resp: {}", resp);
    }
}
