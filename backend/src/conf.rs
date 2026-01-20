use serde::Deserialize;
use std::{env, error::Error, fs::File, io::Read, path::Path};
use tracing::info;

#[derive(Debug, Deserialize, Clone)]
pub struct DbConfig {
    pub conn_conf: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SessionDbConfig {
    pub conn_conf: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LlmConf {
    pub name: String,
    pub api_url: String,
    pub api_key: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LlmsConfig {
    pub llms: Vec<LlmConf>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct EmbeddingModelConfig {
    pub api_url: String,
    pub api_key: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct GetUserDescriptionConfig {
    pub prompt_path: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub db_config: DbConfig,
    pub session_db_config: SessionDbConfig,
    pub embedding_model_config: EmbeddingModelConfig,
    pub llms_config: LlmsConfig,
    pub get_user_description_config: GetUserDescriptionConfig,
}

impl Config {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let conf_path = match env::var("ggg_conf_path") {
            Ok(path) => path,
            Err(_) => "conf.toml".to_string(),
        };
        let path = Path::new(&conf_path);
        info!("using config file: {:?}", path);
        let mut file = File::open(path)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        Ok(toml::from_str(&contents)?)
    }
    pub fn from_str(contents: &str) -> Result<Self, Box<dyn Error>> {
        Ok(toml::from_str(contents)?)
    }
}
