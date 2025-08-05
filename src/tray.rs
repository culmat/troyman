use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use tray_icon::{
    menu::{Menu, MenuEvent},
    TrayIcon, TrayIconBuilder,
};

use crate::types::{AppState, TrafficLight};

pub struct TrayManager {
    app_state: Arc<RwLock<AppState>>,
    tray_icon: TrayIcon,
    current_status: TrafficLight,
}

impl TrayManager {
    pub fn new(app_state: Arc<RwLock<AppState>>) -> Result<Self> {
        // Create a simple green icon (32x32 RGBA)
        let mut icon_data = Vec::new();
        for _ in 0..(32 * 32) {
            icon_data.push(0);   // R
            icon_data.push(255); // G
            icon_data.push(0);   // B
            icon_data.push(255); // A
        }
        
        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(Menu::new()))
            .with_icon(tray_icon::Icon::from_rgba(icon_data, 32, 32)?)
            .with_tooltip("TROYMAN System Monitor")
            .build()?;

        // Handle menu events
        let app_state_clone = app_state.clone();
        std::thread::spawn(move || {
            if let Ok(event) = MenuEvent::receiver().recv() {
                match event.id.0.as_str() {
                    "Show Overlay" => {
                        tokio::runtime::Handle::current().spawn(async move {
                            let mut state = app_state_clone.write().await;
                            state.overlay_visible = !state.overlay_visible;
                        });
                    }
                    "Pin Overlay" => {
                        tokio::runtime::Handle::current().spawn(async move {
                            let mut state = app_state_clone.write().await;
                            state.overlay_pinned = !state.overlay_pinned;
                        });
                    }
                    "Quit" => {
                        std::process::exit(0);
                    }
                    _ => {}
                }
            }
        });

        Ok(Self {
            app_state,
            tray_icon,
            current_status: TrafficLight::Yellow,
        })
    }

    pub async fn update_icon(&mut self, status: TrafficLight) -> Result<()> {
        if self.current_status != status {
            let icon = Self::create_traffic_light_icon(status)?;
            self.tray_icon.set_icon(Some(icon))?;
            self.current_status = status;

            // Update tooltip with current status
            let tooltip = format!("TROYMAN - {}", self.status_to_string(status));
            self.tray_icon.set_tooltip(Some(tooltip))?;
        }
        Ok(())
    }

    fn create_traffic_light_icon(status: TrafficLight) -> Result<tray_icon::Icon> {
        // Create a simple colored icon based on status
        // In a real implementation, you would load actual icon files
        let (r, g, b) = match status {
            TrafficLight::Green => (0, 255, 0),
            TrafficLight::Yellow => (255, 255, 0),
            TrafficLight::Red => (255, 0, 0),
        };

        // Create a simple 16x16 RGBA icon
        let mut rgba_data = vec![0u8; 16 * 16 * 4];
        for i in 0..(16 * 16) {
            let base = i * 4;
            rgba_data[base] = r;     // R
            rgba_data[base + 1] = g; // G
            rgba_data[base + 2] = b; // B
            rgba_data[base + 3] = 255; // A
        }

        Ok(tray_icon::Icon::from_rgba(rgba_data, 16, 16)?)
    }

    fn status_to_string(&self, status: TrafficLight) -> &'static str {
        match status {
            TrafficLight::Green => "All Systems Operational",
            TrafficLight::Yellow => "Warning - Some Issues Detected",
            TrafficLight::Red => "Critical - System Problems",
        }
    }
}
