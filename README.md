# TROYMAN - System Monitoring Traffic Light Application

TROYMAN is a cross-platform system tray application that provides visual monitoring of multiple systems through a traffic light metaphor. It displays system status using colored indicators (green/yellow/red) both in a system tray icon and a desktop overlay window.

## Features

- **Traffic Light Visualization**: System tray icon and desktop overlay with color-coded status
- **Plugin-Based Sensors**: Extensible sensor architecture using Lua scripts
- **Hot Configuration Reload**: Automatically reloads sensor configurations
- **Cross-Platform**: Supports Windows, Linux (GNOME), and macOS
- **Built-in Sensors**: HTTP, Time, Toggle, and Dummy sensors included

## Installation

### Prerequisites

- Rust 1.70 or later
- Platform-specific dependencies:
  - **Linux**: GTK4 development libraries
  - **Windows**: No additional dependencies
  - **macOS**: Xcode command line tools

### Building from Source

```bash
git clone <repository-url>
cd troyman
cargo build --release
```

The executable will be available at `target/release/troyman`.

## Configuration

TROYMAN looks for sensor configurations in the `~/.troyman/` directory. Each sensor is defined by a `.cfg` file.

### Example Sensor Configurations

#### HTTP Sensor (`~/.troyman/google.cfg`)
```ini
name=Google Health Check
type=http
url=https://www.google.com
timeout=5000
interval=10000
```

#### Time Sensor (`~/.troyman/business_hours.cfg`)
```ini
name=Business Hours
type=time
start_hour=9
end_hour=17
timezone=UTC
```

#### Toggle Sensor (`~/.troyman/manual.cfg`)
```ini
name=Manual Toggle
type=toggle
default_status=green
```

#### Dummy Sensor (`~/.troyman/test.cfg`)
```ini
name=Test Sensor
type=dummy
interval=5000
```

## Built-in Sensor Types

### HTTP Sensor
Monitors HTTP endpoint availability and response codes.

**Properties:**
- `url`: Target URL to monitor
- `timeout`: Request timeout in milliseconds (default: 5000)
- `interval`: Check interval in milliseconds (default: 10000)

**Status Logic:**
- Green: HTTP 2xx responses
- Yellow: HTTP 3xx-4xx responses
- Red: HTTP 5xx responses or connection failures

### Time Sensor
Provides status based on current time and configured business hours.

**Properties:**
- `start_hour`: Business hours start (0-23, default: 9)
- `end_hour`: Business hours end (0-23, default: 17)
- `timezone`: Timezone (default: UTC)

**Status Logic:**
- Green: Within business hours
- Yellow: 1 hour before/2 hours after business hours
- Red: Outside business hours

### Toggle Sensor
Manual status control for testing or manual monitoring.

**Properties:**
- `default_status`: Initial status (green/yellow/red, default: green)

**Actions:**
- Double-click to cycle through: green → yellow → red → green

### Dummy Sensor
Random status generator for testing purposes.

**Properties:**
- `interval`: Check interval in milliseconds (default: 5000)

## Usage

### Starting the Application

```bash
./troyman
```

The application will:
1. Create the `~/.troyman/` directory if it doesn't exist
2. Generate example sensor configurations
3. Start monitoring sensors
4. Display a system tray icon

### System Tray Menu

Right-click the tray icon to access:
- **Show Overlay**: Toggle the desktop overlay window
- **Pin Overlay**: Keep overlay visible permanently
- **Quit**: Exit the application

### Desktop Overlay

The overlay window shows individual sensor status indicators:
- Appears when hovering near sensors or via tray menu
- Auto-hides after 3 seconds (unless pinned)
- Double-click sensors to trigger actions

## Creating Custom Sensors

TROYMAN uses embedded Lua scripts for sensor logic. Create custom sensors by:

1. **Adding a Lua script** in the `sensors/` directory
2. **Implementing required functions**:
   ```lua
   function sensor_init()
       -- Initialize sensor
   end
   
   function sensor_check()
       -- Return "green", "yellow", or "red"
   end
   
   function sensor_action()
       -- Handle double-click actions
   end
   ```

3. **Creating a configuration file** in `~/.troyman/`:
   ```ini
   name=My Custom Sensor
   type=my_custom_type
   custom_property=value
   ```

### Available Lua APIs

- **HTTP Client**: `http.get(url, timeout)`
- **Time Utilities**: `time.now()`, `time.hour()`
- **Configuration**: `config.property_name`

## Architecture

TROYMAN follows a hybrid Rust/Lua architecture:

- **Rust Core**: System integration, threading, file watching
- **Lua Sensors**: Business logic, custom sensor implementations
- **Hot Reload**: Automatic configuration and script reloading
- **Cross-Platform**: Platform-specific tray and overlay implementations

## Troubleshooting

### Common Issues

**Tray icon not appearing:**
- Ensure system tray is enabled in your desktop environment
- Check application logs for initialization errors

**Sensors not updating:**
- Verify configuration file syntax
- Check sensor-specific logs
- Ensure network connectivity for HTTP sensors

**Configuration not reloading:**
- Check file permissions in `~/.troyman/` directory
- Verify file watcher functionality

### Logging

Set the `RUST_LOG` environment variable for detailed logging:

```bash
RUST_LOG=debug ./troyman
```

## Development

### Project Structure

```
troyman/
├── src/
│   ├── main.rs              # Application entry point
│   ├── types.rs             # Core data types
│   ├── config.rs            # Configuration management
│   ├── sensor_manager.rs    # Sensor lifecycle management
│   ├── tray.rs              # System tray implementation
│   ├── overlay.rs           # Desktop overlay
│   └── platform/            # Platform-specific code
├── sensors/                 # Lua sensor implementations
└── Cargo.toml
```

### Contributing

1. Fork the repository
2. Create a feature branch
3. Make changes and add tests
4. Submit a pull request

## License

[Specify your license here]
