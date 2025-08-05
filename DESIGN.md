# Troyman - Technical Design Document

## Technology Stack

### Core Application - **Rust**
- **Primary Language**: Rust for the main application framework
- **Rationale**: 
  - Memory safety and performance for system-level operations
  - Excellent cross-platform support
  - Strong threading capabilities for sensor daemon management
  - Native binary distribution without runtime dependencies

### Plugin System - **Lua**
- **Scripting Engine**: Embedded Lua for sensor implementations
- **Rationale**:
  - Lightweight, fast scripting for sensor logic
  - Hot-reloadable sensor configurations and implementations
  - Simple syntax for non-technical users to create custom sensors
  - Excellent C/Rust FFI integration

## Architecture Components

### 1. Core Application (Rust)
```
troyman-core/
├── main.rs              # Application entry point
├── tray/                # System tray management
├── overlay/             # Desktop overlay window
├── sensor_manager/      # Sensor lifecycle management
├── config/              # Configuration file handling
└── platform/            # OS-specific implementations
```

**Key Crates**:
- `tauri-tray` or `tray-icon` - System tray functionality
- `winit` + `wgpu` - Cross-platform windowing and graphics
- `tokio` - Async runtime for sensor management
- `mlua` - Lua integration
- `notify` - File system watching for hot-reload
- `serde` - Configuration serialization

### 2. Sensor Framework (Rust + Lua)

**Rust Sensor Manager**:
- Loads `.cfg` files from `~/.troyman/`
- Spawns Lua VMs for each sensor
- Manages sensor lifecycle and threading
- Aggregates status updates via channels

**Lua Sensor API**:
```lua
-- Example sensor implementation
function sensor_init(config)
    -- Initialize sensor with config properties
end

function sensor_check()
    -- Return status: "green", "yellow", "red"
end

function sensor_action()
    -- Handle double-click action
end
```

### 3. Built-in Sensors (Lua)

**Sensor Configurations** (`~/.troyman/`):
```ini
# http_sensor.cfg
name=Web Server
type=http
url=https://example.com
timeout=5000
```

**Corresponding Lua Implementation**:
```lua
-- sensors/http.lua
local http = require("http_client")

function sensor_check()
    local response = http.get(config.url, config.timeout)
    return response.status < 400 and "green" or "red"
end
```

### 4. Platform Integration

**Windows**:
- Win32 API via `windows-rs` crate
- System tray via Windows Shell API
- Overlay window with transparency

**Linux (GNOME)**:
- GTK4 via `gtk4-rs` crate
- StatusNotifierItem for system tray
- Wayland/X11 overlay support

**macOS**:
- Cocoa via `objc2` crate
- NSStatusItem for menu bar
- NSWindow overlay with appropriate levels

### 5. Configuration System

**File Structure**:
```
~/.troyman/
├── sensors/          # Lua sensor implementations
│   ├── http.lua
│   ├── dummy.lua
│   └── time.lua
├── *.cfg            # Sensor configurations
└── troyman.toml         # Global application settings
```

**Hot Reload Mechanism**:
- File system watcher monitors `~/.troyman/`
- Configuration changes trigger sensor restart
- Lua code changes reload sensor implementations

### 6. Status Aggregation Algorithm

**Traffic Light Logic** (Rust):
```rust
fn aggregate_status(sensors: &[SensorStatus]) -> TrafficLight {
    if sensors.iter().any(|s| s.status == Status::Red) {
        TrafficLight::Red
    } else if sensors.iter().any(|s| s.status == Status::Yellow) {
        TrafficLight::Yellow
    } else {
        TrafficLight::Green
    }
}
```

## Development Workflow

1. **Core Development**: Rust for application framework and platform integration
2. **Sensor Development**: Lua scripts for business logic and custom sensors
3. **Distribution**: Single native binary with embedded Lua runtime
4. **Configuration**: Simple `.cfg` files for sensor setup

## Benefits of This Architecture

- **Performance**: Rust core ensures minimal resource usage
- **Flexibility**: Lua sensors allow easy customization and extension
- **Maintainability**: Clear separation between system-level and business logic
- **Cross-platform**: Single codebase with platform-specific optimizations
- **User-friendly**: Simple configuration files and scripting interface
