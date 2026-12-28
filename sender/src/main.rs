#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod autostart;
mod capture;
mod encoder;
mod gui;
mod i18n;
mod input;
mod mdns;
mod server;
mod tray;
mod updater;
mod virtual_display;

use clap::Parser;
use server::{detect_local_ip, probe_monitors, start_server, StreamConfig};

#[derive(Parser, Debug)]
#[command(
    name = "screenlan-sender",
    version,
    about = "Turn any computer into a secondary display over your local network (LAN)"
)]
struct Args {
    /// Run without graphical interface (terminal / server mode)
    #[arg(long)]
    headless: bool,

    /// Start broadcasting automatically when launching the GUI
    #[arg(long)]
    auto_start: bool,

    /// Listening TCP port (HTTP + WebSocket)
    #[arg(short, long)]
    port: Option<u16>,

    /// Monitor index to capture (0 = primary)
    #[arg(short, long)]
    monitor: Option<usize>,

    /// Target frames per second (1-60)
    #[arg(short, long)]
    fps: Option<u32>,

    /// JPEG quality (20-98)
    #[arg(short, long)]
    quality: Option<u8>,

    /// Resolution scale factor (0.25 to 1.0)
    #[arg(short, long)]
    scale: Option<f32>,

    /// List available monitors and exit
    #[arg(long)]
    list_monitors: bool,

    /// Stream an animated test pattern (useful for network testing)
    #[arg(long)]
    test_pattern: bool,
}

fn main() {
    updater::cleanup_old_binary();
    let args = Args::parse();

    if args.list_monitors {
        match probe_monitors(args.test_pattern) {
            Ok(monitors) => {
                println!("Available monitors:");
                for m in &monitors {
                    let primary = if m.is_primary { " [primary]" } else { "" };
                    println!(
                        "  [{}] {} — {}x{}{}",
                        m.index, m.name, m.width, m.height, primary
                    );
                }
            }
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    let settings = autostart::AppSettings::load();
    let effective_port = args.port.unwrap_or(settings.port);
    let config = StreamConfig {
        fps: args.fps.unwrap_or(settings.fps).clamp(1, 60),
        quality: args.quality.unwrap_or(settings.quality).clamp(20, 98),
        scale: args.scale.unwrap_or(settings.scale).clamp(0.25, 1.0),
        monitor: args.monitor.unwrap_or(settings.monitor),
        adaptive: settings.adaptive_quality,
        allow_remote_input: settings.allow_remote_input,
        audio_enabled: settings.audio_enabled,
    };

    if args.headless {
        let lang_code = i18n::Lang::load().code().to_string();
        let srv = match start_server(effective_port, config.clone(), args.test_pattern, lang_code) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        };

        let ip = detect_local_ip();
        println!("\n╔══════════════════════════════════════════════════════╗");
        println!("║           ScreenLAN — Sender (Headless)              ║");
        println!("╚══════════════════════════════════════════════════════╝");
        println!("  Local IP address  : {ip}:{effective_port}");
        println!("  Direct LAN link   : http://{ip}:{effective_port}/");
        if srv.mdns_active {
            println!("  mDNS link         : http://{}:{effective_port}/", mdns::MDNS_HOSTNAME);
        }
        println!(
            "  Settings          : {} FPS | Quality {}% | Scale {:.0}%",
            config.fps,
            config.quality,
            config.scale * 100.0
        );
        println!("\n  Press Ctrl+C to stop.\n");

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let _ = tokio::signal::ctrl_c().await;
        });
        srv.stop();
        return;
    }

    // Under ChromeOS Crostini (Sommelier), winit's Wayland backend has broken pointer/click handling.
    #[cfg(target_os = "linux")]
    if std::env::var_os("SOMMELIER_VERSION").is_some() && std::env::var_os("DISPLAY").is_some() {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("EGL_PLATFORM");
    }

    let auto_start = args.auto_start || settings.auto_start_broadcast;
    if let Err(e) = gui::run_gui(effective_port, config, args.test_pattern, auto_start) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
