use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::task::JoinHandle;

use crate::config::ConfigManager;
use crate::types::{AppState, SensorConfig, SensorData, SensorStatus};

pub struct SensorManager {
    app_state: Arc<RwLock<AppState>>,
    sensor_handles: Arc<RwLock<HashMap<String, JoinHandle<()>>>>,
}

impl SensorManager {
    pub async fn new(app_state: Arc<RwLock<AppState>>) -> Result<Arc<Self>> {
        let manager = Arc::new(Self {
            app_state,
            sensor_handles: Arc::new(RwLock::new(HashMap::new())),
        });

        Ok(manager)
    }

    pub async fn load_sensors(&self, config_manager: &ConfigManager) -> Result<()> {
        log::info!("Loading sensor configurations");

        // Stop all existing sensors
        self.stop_all_sensors().await;

        // Load new configurations
        let configs = config_manager.load_sensor_configs().await?;
        
        // Start sensors for each configuration
        for (id, config) in configs {
            if let Err(e) = self.start_sensor(id.clone(), config).await {
                log::error!("Failed to start sensor {}: {}", id, e);
            }
        }

        Ok(())
    }

    async fn start_sensor(&self, id: String, config: SensorConfig) -> Result<()> {
        log::info!("Starting sensor: {} ({})", config.name, config.sensor_type);

        // Add sensor to app state
        {
            let mut state = self.app_state.write().await;
            state.add_sensor(SensorData {
                id: id.clone(),
                config: config.clone(),
                status: SensorStatus::Unknown,
                last_updated: std::time::SystemTime::now(),
                error_message: None,
            });
        }

        // Start sensor thread
        let app_state = self.app_state.clone();
        let sensor_id = id.clone();
        let sensor_config = config.clone();

        let handle = tokio::spawn(async move {
            if let Err(e) = Self::run_sensor_loop(app_state, sensor_id.clone(), sensor_config).await {
                log::error!("Sensor {} crashed: {}", sensor_id, e);
            }
        });

        // Store handle for cleanup
        let mut handles = self.sensor_handles.write().await;
        handles.insert(id, handle);

        Ok(())
    }

    async fn run_sensor_loop(
        app_state: Arc<RwLock<AppState>>,
        sensor_id: String,
        config: SensorConfig,
    ) -> Result<()> {
        // Get interval from config (default to 10 seconds)
        let interval = config.properties
            .get("interval")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(10000);

        let mut interval_timer = tokio::time::interval(Duration::from_millis(interval));

        loop {
            interval_timer.tick().await;

            let status = match config.sensor_type.as_str() {
                "dummy" => Self::check_dummy_sensor(&config).await,
                "http" => Self::check_http_sensor(&config).await,
                "time" => Self::check_time_sensor(&config).await,
                "toggle" => Self::check_toggle_sensor(&config).await,
                _ => (SensorStatus::Red, Some("Unknown sensor type".to_string())),
            };

            // Update sensor status
            {
                let mut state = app_state.write().await;
                state.update_sensor(sensor_id.clone(), status.0, status.1);
            }
        }
    }

    async fn check_dummy_sensor(_config: &SensorConfig) -> (SensorStatus, Option<String>) {
        let rand: f64 = rand::random();
        
        if rand < 0.7 {
            (SensorStatus::Green, None)
        } else if rand < 0.9 {
            (SensorStatus::Yellow, None)
        } else {
            (SensorStatus::Red, None)
        }
    }

    async fn check_http_sensor(config: &SensorConfig) -> (SensorStatus, Option<String>) {
        let url = config.properties.get("url").cloned().unwrap_or_else(|| "http://localhost".to_string());
        let timeout = config.properties
            .get("timeout")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(5000);

        let client = reqwest::Client::new();
        let timeout_duration = Duration::from_millis(timeout);

        match client.get(&url).timeout(timeout_duration).send().await {
            Ok(response) => {
                let status_code = response.status().as_u16();
                if status_code >= 200 && status_code < 300 {
                    (SensorStatus::Green, None)
                } else if status_code >= 300 && status_code < 500 {
                    (SensorStatus::Yellow, Some(format!("HTTP {}", status_code)))
                } else {
                    (SensorStatus::Red, Some(format!("HTTP {}", status_code)))
                }
            }
            Err(e) => (SensorStatus::Red, Some(e.to_string())),
        }
    }

    async fn check_time_sensor(config: &SensorConfig) -> (SensorStatus, Option<String>) {
        use chrono::prelude::*;
        
        let now = chrono::Utc::now();
        let current_hour = now.hour();
        
        let start_hour = config.properties
            .get("start_hour")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(9);
        let end_hour = config.properties
            .get("end_hour")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(17);

        if current_hour >= start_hour && current_hour < end_hour {
            (SensorStatus::Green, None) // Business hours
        } else if current_hour >= start_hour.saturating_sub(1) && current_hour < start_hour {
            (SensorStatus::Yellow, Some("Starting soon".to_string())) // Starting soon
        } else if current_hour >= end_hour && current_hour < end_hour + 2 {
            (SensorStatus::Yellow, Some("Recently ended".to_string())) // Recently ended
        } else {
            (SensorStatus::Red, Some("Off hours".to_string())) // Off hours
        }
    }

    async fn check_toggle_sensor(_config: &SensorConfig) -> (SensorStatus, Option<String>) {
        // For toggle sensor, we'll just return green by default
        // In a real implementation, this would maintain state
        (SensorStatus::Green, None)
    }

    async fn stop_all_sensors(&self) {
        let mut handles = self.sensor_handles.write().await;
        for (id, handle) in handles.drain() {
            log::info!("Stopping sensor: {}", id);
            handle.abort();
        }

        // Clear sensors from app state
        let mut state = self.app_state.write().await;
        state.sensors.clear();
    }
}
