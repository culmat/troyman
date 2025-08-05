// Platform-specific implementations

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "macos")]
pub mod macos;

// Re-export platform-specific modules
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(target_os = "macos")]
pub use macos::*;

// Common platform interface
pub trait PlatformTray {
    fn create_tray() -> anyhow::Result<Self>
    where
        Self: Sized;
    fn update_icon(&mut self, status: crate::types::TrafficLight) -> anyhow::Result<()>;
    fn show_notification(&self, title: &str, message: &str) -> anyhow::Result<()>;
}

pub trait PlatformOverlay {
    fn create_overlay() -> anyhow::Result<Self>
    where
        Self: Sized;
    fn show(&mut self) -> anyhow::Result<()>;
    fn hide(&mut self) -> anyhow::Result<()>;
    fn update_sensors(&mut self, sensors: &std::collections::HashMap<String, crate::types::SensorData>) -> anyhow::Result<()>;
}
