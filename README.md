# ScreenLAN

Turn any computer into a secondary display over your local network (LAN).

ScreenLAN splits the workflow into two lightweight components:

- **Sender (`sender/`)**: A cross-platform Rust desktop application (Linux, Windows, macOS) with a native graphical interface that captures a monitor (physical or virtual) and streams JPEG frames over WebSocket.
- **Receiver (`web/`)**: A zero-dependency web application (HTML, CSS, JavaScript) hosted on a web server where you enter the sender's local IP address to view the stream in fullscreen.

Live receiver instance: http://screenlan.adt-app.fr/

---

## Features

- Low-latency LAN video streaming over WebSocket with frame dropping to prevent lag buildup
- Native desktop GUI built with `egui` / `eframe` (plus a `--headless` CLI mode)
- Live runtime controls from both the desktop app and the web receiver: monitor selection, target FPS (15 / 30 / 60), JPEG quality (30% - 95%), and resolution scale (50% / 75% / 100%)
- Built-in animated test pattern mode (`--test-pattern`) for verifying network connectivity and latency
- Virtual secondary display management panel (Linux `xrandr`, Windows Virtual Display Driver, macOS BetterDisplay integration)
- Fullscreen mode with auto-hiding HUD (FPS, RTT latency, bitrate, resolution), automatic reconnection, and Screen Wake Lock
- Native packaging support for Linux (`.deb`), Windows (NSIS installer), and macOS (`.dmg`)

---

## Project Structure

```text
Screenlan/
├── sender/                 # Rust desktop sender application (GUI + WebSocket server)
│   ├── src/
│   │   ├── main.rs         # Entry point, CLI flags, GUI / headless launcher
│   │   ├── gui.rs          # Native egui desktop interface
│   │   ├── server.rs       # Axum HTTP + WebSocket streaming server
│   │   ├── capture.rs      # Screen capture (xcap + pure-Rust X11 fallback + test pattern)
│   │   ├── encoder.rs      # Fast JPEG packet encoder and downscaler
│   │   └── virtual_display.rs # OS virtual secondary monitor helpers
│   ├── assets/             # Application icons (SVG and PNG)
│   └── Packager.toml       # cargo-packager configuration
├── web/                    # Static web receiver (index.html, style.css, app.js)
├── packaging/              # Linux .desktop entry and .deb build script
└── .github/workflows/      # Multi-OS release build workflow (triggered on v* tags)
```

---

## Quick Start

### 1. Run the Sender (Host PC)

#### Prerequisites

- Rust toolchain (`rustc` and `cargo`)
- **Windows / macOS**: No extra system packages required. On macOS, grant Screen Recording permission in System Settings.
- **Linux (Ubuntu / Debian)** for full native capture (`xcap` X11 + Wayland PipeWire):
  ```bash
  sudo apt install libxcb1-dev libxrandr-dev libpipewire-0.3-dev libclang-dev pkg-config
  ```

#### Build and Launch

```bash
cd sender
cargo run --release
```

To build without native C capture headers on Linux (uses pure-Rust X11 capture and test pattern):

```bash
cd sender
cargo run --release --no-default-features
```

Optional CLI flags:

```bash
# Run without GUI (terminal mode)
screenlan-sender --headless --port 9876 --fps 30 --quality 75

# List available monitors
screenlan-sender --list-monitors

# Stream an animated test pattern
screenlan-sender --test-pattern
```

### 2. Connect from the Receiver (Secondary PC)

1. Start broadcasting in the **ScreenLAN** desktop application and note the local IP address and port (default `9876`).
2. Make sure the host firewall allows incoming TCP traffic on port `9876` on your private network.
3. On the secondary PC (on the same LAN), open http://screenlan.adt-app.fr/ (or your own self-hosted copy of `web/`).
4. Enter the sender's local IP address and port, click **Connect**, and switch to **Fullscreen**.

> **Note on HTTPS / Mixed Content:** Browsers block `ws://` connections to local IP addresses when the receiver page is served over `https://`. Open the receiver over `http://` or allow insecure content for that site in your browser settings.

---

## Secondary Virtual Display Setup

To use the receiving PC as an extended display (rather than mirroring your primary screen), the host OS needs a virtual monitor:

- **Windows 10 / 11**: Install the open-source [Virtual Display Driver (MttVDD)](https://github.com/VirtualDrivers/Virtual-Display-Driver/releases). Once installed, ScreenLAN can enable/disable it directly from the GUI and capture it as a separate monitor.
- **Linux (X11)**: Configure a virtual output (`xserver-xorg-video-dummy` or `evdi`). ScreenLAN can create and position the virtual output via `xrandr` directly from the GUI.
- **macOS**: Use [BetterDisplay](https://github.com/waydabber/BetterDisplay/releases) to create a virtual display, then refresh and select it in ScreenLAN.

---

## Building Installers

### Linux (`.deb`)

```bash
cd sender && cargo build --release
../packaging/build-deb.sh
sudo apt install ../dist/screenlan_0.2.0_amd64.deb
```

### Windows, macOS, and Linux via `cargo-packager`

```bash
cargo install cargo-packager --locked
cd sender
cargo build --release
cargo packager --release
```

---

## Hosting the Web Receiver Yourself

Copy the three static files in `web/` (`index.html`, `style.css`, `app.js`) to any static web server or shared hosting provider. No build step or backend runtime is required.
