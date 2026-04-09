use log::info;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub fn get_config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("how")
}

fn get_data_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("how")
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub ai: AiConfig,
    pub cache: CacheConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AiConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CacheConfig {
    pub ttl_hours: u64,
    pub db_path: String,
}

impl Default for Config {
    fn default() -> Self {
        let data_dir = get_data_path();
        Self {
            ai: AiConfig {
                base_url: "https://api.openai.com/v1".to_string(),
                model: "gpt-4o-mini".to_string(),
                api_key: String::new(),
            },
            cache: CacheConfig {
                ttl_hours: 720,
                db_path: data_dir.join("cache.db").to_string_lossy().to_string(),
            },
        }
    }
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let config_path = get_config_path().join("config.toml");

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            // Validate api_key
            if config.ai.api_key.is_empty() {
                return Err(anyhow::anyhow!(
                    "API key not found in config. Please set `api_key` in {}",
                    config_path.display()
                ));
            }
            Ok(config)
        } else {
            // Create default config
            let config = Config::default();
            let config_dir = get_config_path();
            std::fs::create_dir_all(&config_dir)?;
            let config_str = toml::to_string_pretty(&config)?;
            std::fs::write(&config_path, &config_str)?;
            info!("配置文件已创建: {}", config_path.display());
            info!("请编辑配置文件添加你的 API key。");
            Err(anyhow::anyhow!(
                "Config file created at {}. Please add your API key.",
                config_path.display()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.ai.base_url, "https://api.openai.com/v1");
        assert_eq!(config.ai.model, "gpt-4o-mini");
    }
}
