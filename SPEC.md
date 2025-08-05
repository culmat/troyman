# Troyman - System Monitoring Traffic Light Application

## Overview
Troyman is a system tray application that provides visual monitoring of multiple systems through a traffic light metaphor. It displays system status using colored indicators (green/yellow/red) both in a system tray icon and a desktop overlay window.

## Core Features

### **Traffic Light Visualization**
- **System Tray Icon**: Displays an animated traffic light that changes color based on overall system health
- **Desktop Overlay**: Shows individual sensor icons with labels that can auto-hide or be pinned visible
- **Color Coding**: Green (healthy), Yellow (warning), Red (critical/down)

### **Plugin-Based Sensor Architecture**
- **Configuration-Driven**: Sensors defined via `.cfg` files in `~/.troyman/` directory
- **Extensible**: Support for custom sensor implementations
- **Built-in Sensors**:
  - `DummySensor` - Random status for testing
  - `HTTPSensor` - Monitor HTTP endpoint availability
  - `TimeSensor` - Time-based status indicators
  - `ToggleSensor` - Manual status toggle

### **Configuration System**
- **Properties Files**: Each sensor configured via `name.cfg` files containing:
  ```
  name=Display Name
  type=<Sesnor type>
  [sensor-specific properties]
  ```
- **Hot Loading**: Automatically loads all `.cfg` files from `~/.troyman/` on startup

### **User Interface**
- **System Tray Integration**: Right-click menu for sensor control and application management
- **Auto-Hide Overlay**: Desktop window that appears on mouse interaction and auto-hides
- **Interactive Elements**: Double-click sensors to trigger actions, hover for labels
- **Balloon Notifications**: Status change alerts in system tray

### **Technical Architecture**
- **Multi-threaded**: Each sensor runs in its own daemon thread
- **Property Change Events**: Real-time status updates through observer pattern
- **Cross-platform**: Windows 11, Linux ( Gnome ) , and macOS support
- **Distribution**: as native stand alone binary

The application automatically aggregates all sensor statuses into a single traffic light indicator, providing at-a-glance system health monitoring.
