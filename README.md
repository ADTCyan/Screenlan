# ScreenLAN

Turn any computer, tablet, or phone into a secondary display over your local network (LAN).

ScreenLAN is a lightweight, self-contained desktop sender written in Rust that captures a physical or virtual monitor (including the mouse cursor) and streams low-latency JPEG frames over WebSocket. It embeds its own web receiver directly on your local network — **no external server, account, or internet connection required**.

---

## Features

- **Zero-setup web receiver built in**: Open `http://<LOCAL_IP>:9876/`, `http://screenlan.local:9876/` (mDNS), or scan the built-in **QR code** from any browser on your LAN — no external server or HTTPS issues.
- **Pipelined multi-monitor streaming**: Dedicated capture and JPEG encoding threads run in parallel, with independent monitor selection per connected receiver so multiple devices can display different screens simultaneously.
- **Dirty-region delta streaming & frame skipping**: Skips identical frames and sends only changed screen rectangles (`SLT1` delta tiles) to dramatically reduce CPU usage and Wi-Fi bandwidth.
- **Adaptive quality / FPS (ABR)**: Automatically adjusts JPEG quality and frame rate based on measured Wi-Fi latency (RTT).
- **Real OS cursor rendering**: Captures and composites the actual Windows cursor bitmap (arrow, hand, I-beam text cursor, resize arrows) and renders cursor overlays across Linux and macOS.
- **Optional remote mouse, touch & keyboard control**: Enable remote input across Windows, Linux, and macOS (with automatic double-cursor hiding on the web canvas) to click, scroll, type, or use a tablet as a secondary touchscreen.
- **System audio streaming**: Stream host PC audio (WASAPI loopback on Windows, PipeWire/PulseAudio `.monitor` on Linux) directly to the receiver browser via Web Audio API.
- **PWA fullscreen mode & keyboard shortcuts**: Add ScreenLAN to your home screen on iPad/iPhone/Android for true chromeless fullscreen, and use `F` (fullscreen), `R` (rotate), `M` (audio), and `C` (remote control) on desktop browsers.
- **System Tray, OS login autostart & persistent settings**: Remembers your port, monitor, FPS, quality, scale, and options across restarts, with minimize-to-tray and `--auto-start`.
- **Silent background auto-updates**: Automatically checks GitHub Releases and updates in place without reinstalling.
- **Multilingual desktop & web UI**: Choose between **French, English, Spanish, and German** during installation or anytime in the desktop app and web receiver.
- **Native desktop GUI + headless CLI**: Modern dark `egui`/`eframe` interface with a `--headless` terminal mode.
- **Live runtime controls** (from both the desktop app and the browser): monitor selection, target FPS (`15` / `30` / `60`), JPEG quality (`30%` – `95%`), and resolution scale (`50%` / `75%` / `100%`).
- **Fullscreen HUD**: Auto-hiding overlay showing FPS, RTT latency, bitrate, and resolution, with Screen Wake Lock and automatic reconnection.
- **Virtual secondary display support**: Extend your desktop instead of mirroring your primary screen.
- **Native installers**: Pre-built packages for **Windows** (`.exe` NSIS), **Linux** (`.deb`), and **macOS** (`.dmg`).

---

## Download & Install

Download the latest installer for your operating system from the [GitHub Releases](https://github.com/ADTCyan/Screenlan/releases) page:

- **Windows (x64)**: Run `screenlan-sender_0.5.0_x64-setup.exe`.
- **Linux (Debian / Ubuntu amd64)**:
  ```bash
  sudo apt install ./screenlan-sender_0.5.0_amd64.deb
  ```
- **macOS (Apple Silicon / Intel)**: Open `ScreenLAN_0.5.0_aarch64.dmg` (M1–M4) or `ScreenLAN_0.5.0_x64.dmg` (Intel) and drag **ScreenLAN** to Applications. On first launch, grant **Screen Recording** permission in *System Settings → Privacy & Security*.

---

## Quick Start

### 1. Start Broadcasting on the Host PC

1. Launch **ScreenLAN** on the computer whose screen you want to share.
2. Select the monitor you want to stream (physical or virtual) and click **Start Broadcasting** (*Démarrer la diffusion*).
3. Note the direct local LAN URL displayed in the app, for example:
   ```text
   http://192.168.1.42:9876/
   ```
4. If your OS firewall prompts you on first launch, allow incoming connections on port `9876` for your local network (Private and/or Public depending on your network profile).

### 2. View the Display on the Secondary Device

1. Make sure the secondary computer (or tablet/phone) is connected to the **same local network (LAN / Wi-Fi)** as the host PC.
2. Open a web browser and go directly to the local IP link shown by ScreenLAN:
   ```text
   http://<HOST_LOCAL_IP>:9876/
   ```
3. The embedded web receiver connects automatically. Click **Fullscreen** (*Plein écran*) to use the device as a secondary monitor.

---

## Virtual Secondary Display Setup (Extended Desktop)

By default, ScreenLAN captures an existing physical monitor. To use your secondary device as a **true extended monitor** (with its own desktop space rather than mirroring your main screen), install a virtual display driver on the host PC:

### Windows 10 / 11 — Virtual Display Driver (Recommended)

Use the open-source [Virtual Display Driver](https://github.com/VirtualDrivers/Virtual-Display-Driver) to create a virtual monitor on Windows without a physical HDMI dummy plug:

1. Download and install the latest release from [https://github.com/VirtualDrivers/Virtual-Display-Driver](https://github.com/VirtualDrivers/Virtual-Display-Driver) (follow the driver installation instructions in that repository).
2. Open **Windows Settings → System → Display** and set multiple displays to **Extend these displays**, then arrange the virtual monitor to the left or right of your primary screen.
3. In **ScreenLAN**, click **Refresh** (*Actualiser*), select the newly created virtual monitor in the monitor list (or toggle it from the built-in *Virtual Secondary Display* panel), and start broadcasting.
4. Open `http://<HOST_LOCAL_IP>:9876/` on your secondary device — you can now drag windows seamlessly onto it as a real second screen.

### Linux (X11)

Configure a virtual output (`xserver-xorg-video-dummy` or `evdi`). ScreenLAN can create, position, and remove virtual `xrandr` outputs directly from its GUI.

### macOS

Install [BetterDisplay](https://github.com/waydabber/BetterDisplay/releases) to create a virtual display, then click **Refresh** in ScreenLAN and select the virtual monitor.

---

## Project Structure

```text
Screenlan/
├── sender/                 # Rust desktop sender application (GUI + embedded web/WS server)
│   ├── src/
│   │   ├── main.rs         # Entry point, CLI flags, GUI / headless launcher
│   │   ├── gui.rs          # Native egui desktop interface
│   │   ├── server.rs       # Axum HTTP + WebSocket streaming server (embeds web/)
│   │   ├── capture.rs      # Screen capture (xcap + X11 fallback + cursor overlay + test pattern)
│   │   ├── encoder.rs      # Fast JPEG packet encoder and downscaler
│   │   └── virtual_display.rs # OS virtual secondary monitor helpers
│   ├── assets/             # Application icons (SVG and PNG)
│   └── Packager.toml       # cargo-packager configuration (NSIS, DEB, DMG)
├── web/                    # Embedded static web receiver (index.html, style.css, app.js)
├── packaging/              # Linux .desktop entry and .deb build script
└── .github/workflows/      # Multi-OS installer build workflow (Windows, Linux, macOS)
```

---

## Building from Source

### Prerequisites

- Rust toolchain (`rustc` and `cargo`)
- **Windows / macOS**: No extra system packages required.
- **Linux (Ubuntu / Debian)** for full native capture (`xcap` X11 + Wayland PipeWire):
  ```bash
  sudo apt install libxcb1-dev libxrandr-dev libpipewire-0.3-dev libclang-dev pkg-config libssl-dev libasound2-dev
  ```

### Run Locally

```bash
cd sender
cargo run --release
```

To build without native C capture headers on Linux (pure-Rust X11 capture + test pattern):

```bash
cd sender
cargo run --release --no-default-features
```

### Optional CLI Flags

```bash
# Run without GUI (terminal mode)
screenlan-sender --headless --port 9876 --fps 30 --quality 75

# List available monitors
screenlan-sender --list-monitors

# Stream an animated test pattern
screenlan-sender --test-pattern
```

### Building Native Installers

```bash
cargo install cargo-packager --locked
cd sender
cargo build --release
cargo packager --release --formats nsis   # Windows (.exe)
cargo packager --release --formats deb    # Linux (.deb)
cargo packager --release --formats dmg    # macOS (.dmg)
```
