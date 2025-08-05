use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SensorStatus {
    Green,
    Yellow,
    Red,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrafficLight {
    Green,
    Yellow,
    Red,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorConfig {
    pub name: String,
    pub sensor_type: String,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct SensorData {
    pub id: String,
    pub config: SensorConfig,
    pub status: SensorStatus,
    pub last_updated: std::time::SystemTime,
    pub error_message: Option<String>,
}

#[derive(Debug)]
pub struct AppState {
    pub sensors: HashMap<String, SensorData>,
    pub overlay_visible: bool,
    pub overlay_pinned: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            sensors: HashMap::new(),
            overlay_visible: false,
            overlay_pinned: false,
        }
    }

    pub fn update_sensor(&mut self, id: String, status: SensorStatus, error: Option<String>) {
        if let Some(sensor) = self.sensors.get_mut(&id) {
            sensor.status = status;
            sensor.last_updated = std::time::SystemTime::now();
            sensor.error_message = error;
        }
    }

    pub fn add_sensor(&mut self, sensor: SensorData) {
        self.sensors.insert(sensor.id.clone(), sensor);
    }

    pub fn remove_sensor(&mut self, id: &str) {
        self.sensors.remove(id);
    }

    pub fn aggregate_status(&self) -> TrafficLight {
        if self.sensors.is_empty() {
            return TrafficLight::Yellow;
        }

        let has_red = self.sensors.values().any(|s| matches!(s.status, SensorStatus::Red));
        let has_yellow = self.sensors.values().any(|s| matches!(s.status, SensorStatus::Yellow | SensorStatus::Unknown));

        if has_red {
            TrafficLight::Red
        } else if has_yellow {
            TrafficLight::Yellow
        } else {
            TrafficLight::Green
        }
    }
}

impl From<SensorStatus> for TrafficLight {
    fn from(status: SensorStatus) -> Self {
        match status {
            SensorStatus::Green => TrafficLight::Green,
            SensorStatus::Yellow | SensorStatus::Unknown => TrafficLight::Yellow,
            SensorStatus::Red => TrafficLight::Red,
        }
    }
}
