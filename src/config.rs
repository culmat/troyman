use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::fs;

use crate::types::SensorConfig;

#[derive(Debug, Deserialize)]
struct RawConfig {
    name: String,
    #[serde(rename = "type")]
    sensor_type: String,
    #[serde(flatten)]
    properties: HashMap<String, String>,
}

pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    pub async fn new() -> Result<Self> {
        let config_dir = dirs::home_dir()
            .context("Failed to get home directory")?
            .join(".troyman");

        // Create config directory if it doesn't exist
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir).await
                .context("Failed to create config directory")?;
            
            // Create example sensor configs
            Self::create_example_configs(&config_dir).await?;
        }

        Ok(Self { config_dir })
    }

    pub async fn load_sensor_configs(&self) -> Result<HashMap<String, SensorConfig>> {
        let mut configs = HashMap::new();
        let mut entries = fs::read_dir(&self.config_dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("cfg") {
                if let Ok(config) = self.load_single_config(&path).await {
                    let id = path.file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("unknown")
                        .to_string();
                    configs.insert(id, config);
                }
            }
        }

        Ok(configs)
    }

    async fn load_single_config(&self, path: &Path) -> Result<SensorConfig> {
        let content = fs::read_to_string(path).await?;
        let raw_config = self.parse_properties(&content)?;

        Ok(SensorConfig {
            name: raw_config.name,
            sensor_type: raw_config.sensor_type,
            properties: raw_config.properties,
        })
    }

    fn parse_properties(&self, content: &str) -> Result<RawConfig> {
        let mut name = String::new();
        let mut sensor_type = String::new();
        let mut properties = HashMap::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim();

                match key {
                    "name" => name = value.to_string(),
                    "type" => sensor_type = value.to_string(),
                    _ => {
                        properties.insert(key.to_string(), value.to_string());
                    }
                }
            }
        }

        if name.is_empty() || sensor_type.is_empty() {
            anyhow::bail!("Config must have both 'name' and 'type' properties");
        }

        Ok(RawConfig {
            name,
            sensor_type,
            properties,
        })
    }

    pub async fn start_watching(&self, _sensor_manager: Arc<crate::sensor_manager::SensorManager>) -> Result<()> {
        // Simplified implementation - just log that watching would start
        log::info!("File watching would be started here (simplified for demo)");
        Ok(())
    }

    async fn create_example_configs(config_dir: &Path) -> Result<()> {
        // Create dummy sensor config
        let dummy_config = r#"name=Test Sensor
type=dummy
interval=5000
"#;
        fs::write(config_dir.join("dummy.cfg"), dummy_config).await?;

        // Create HTTP sensor config
        let http_config = r#"name=Google Health Check
type=http
url=https://www.google.com
timeout=5000
interval=10000
"#;
        fs::write(config_dir.join("google.cfg"), http_config).await?;

        // Create time sensor config
        let time_config = r#"name=Business Hours
type=time
start_hour=9
end_hour=17
timezone=UTC
"#;
        fs::write(config_dir.join("business_hours.cfg"), time_config).await?;

        // Create toggle sensor config
        let toggle_config = r#"name=Manual Toggle
type=toggle
default_status=green
"#;
        fs::write(config_dir.join("manual.cfg"), toggle_config).await?;

        Ok(())
    }
}
