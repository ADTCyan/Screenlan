#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod encoder;
mod gui;
mod i18n;
mod server;
mod updater;
mod virtual_display;

use clap::Parser;
use server::{detect_local_ip, probe_monitors, start_server, StreamConfig};

#[derive(Parser, Debug)]
#[command(
    name = "screenlan-sender",
    version,
    about = "Diffuse votre écran sur le réseau local (LAN) vers le récepteur web ScreenLAN"
)]
struct Args {
    /// Lancer sans interface graphique (mode terminal / serveur)
    #[arg(long)]
    headless: bool,

    /// Port TCP d'écoute (HTTP + WebSocket)
    #[arg(short, long, default_value_t = 9876)]
    port: u16,

    /// Index de l'écran à capturer (0 = premier écran)
    #[arg(short, long, default_value_t = 0)]
    monitor: usize,

    /// Images par seconde cibles (1-60)
    #[arg(short, long, default_value_t = 30)]
    fps: u32,

    /// Qualité JPEG (20-98)
    #[arg(short, long, default_value_t = 75)]
    quality: u8,

    /// Facteur d'échelle (0.25 à 1.0)
    #[arg(short, long, default_value_t = 1.0)]
    scale: f32,

    /// Lister les écrans disponibles puis quitter
    #[arg(long)]
    list_monitors: bool,

    /// Diffuser une mire animée (utile pour tester le réseau sans écran)
    #[arg(long)]
    test_pattern: bool,
}

fn main() {
    updater::cleanup_old_binary();
    let args = Args::parse();

    if args.list_monitors {
        match probe_monitors(args.test_pattern) {
            Ok(monitors) => {
                println!("Écrans disponibles :");
                for m in &monitors {
                    let primary = if m.is_primary { " [principal]" } else { "" };
                    println!("  [{}] {} — {}x{}{}", m.index, m.name, m.width, m.height, primary);
                }
            }
            Err(e) => {
                eprintln!("❌ {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    let config = StreamConfig {
        fps: args.fps.clamp(1, 60),
        quality: args.quality.clamp(20, 98),
        scale: args.scale.clamp(0.25, 1.0),
        monitor: args.monitor,
    };

    if args.headless {
        let srv = match start_server(args.port, config.clone(), args.test_pattern) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("❌ {e}");
                std::process::exit(1);
            }
        };

        let ip = detect_local_ip();
        println!("\n╔══════════════════════════════════════════════════════╗");
        println!("║           ScreenLAN — Émetteur (Headless)            ║");
        println!("╚══════════════════════════════════════════════════════╝");
        println!("  🌐 Local IP address  : {ip}:{}", args.port);
        println!("  🔗 Direct LAN link   : http://{ip}:{}/", args.port);
        println!("  ⚙️  Paramètres         : {} FPS | Qualité {}% | Échelle {:.0}%", config.fps, config.quality, config.scale * 100.0);
        println!("\n  Appuyez sur Ctrl+C pour arrêter.\n");

        // Block until Ctrl+C
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let _ = tokio::signal::ctrl_c().await;
        });
        srv.stop();
        return;
    }

    // Under ChromeOS Crostini (Sommelier), winit's Wayland backend has broken pointer/click handling.
    // Force the X11 (XWayland) backend automatically when DISPLAY is available.
    #[cfg(target_os = "linux")]
    if std::env::var_os("SOMMELIER_VERSION").is_some() && std::env::var_os("DISPLAY").is_some() {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("EGL_PLATFORM");
    }

    if let Err(e) = gui::run_gui(args.port, config, args.test_pattern) {
        eprintln!("❌ {e}");
        std::process::exit(1);
    }
}
