use anyhow::Result;
use log::info;
use std::sync::Arc;
use tokio::sync::RwLock;

mod config;
mod overlay;
mod platform;
mod sensor_manager;
mod tray;
mod types;

use config::ConfigManager;
use overlay::OverlayWindow;
use sensor_manager::SensorManager;
use tray::TrayManager;
use types::AppState;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    info!("Starting TROYMAN application");

    // Initialize application state
    let app_state = Arc::new(RwLock::new(AppState::new()));

    // Initialize configuration manager
    let config_manager = ConfigManager::new().await?;

    // Initialize sensor manager
    let sensor_manager = SensorManager::new(app_state.clone()).await?;

    // Load initial sensor configurations
    sensor_manager.load_sensors(&config_manager).await?;

    // Initialize system tray
    let mut tray_manager = TrayManager::new(app_state.clone())?;

    // Initialize overlay window
    let mut overlay_window = OverlayWindow::new(app_state.clone()).await?;

    // Start file watching for hot reload
    config_manager.start_watching(sensor_manager.clone()).await?;

    info!("TROYMAN application started successfully");

    // Keep the application running
    loop {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        // Update tray icon based on aggregated status
        let current_status = {
            let state = app_state.read().await;
            state.aggregate_status()
        };
        
        tray_manager.update_icon(current_status).await?;
        overlay_window.update_sensors().await?;
    }
}
