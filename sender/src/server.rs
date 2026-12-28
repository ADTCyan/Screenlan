use std::{
    net::SocketAddr,
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{header, HeaderMap, HeaderValue},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, oneshot};
use tower_http::cors::{Any, CorsLayer};

use crate::audio;
use crate::capture::{Capturer, MonitorInfo};
use crate::encoder::{self, FrameDiff};
use crate::input::{self, RemoteInputEvent};
use crate::mdns::{MdnsAdvertiser, MDNS_HOSTNAME};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamConfig {
    pub fps: u32,
    pub quality: u8,
    pub scale: f32,
    pub monitor: usize,
    pub adaptive: bool,
    pub allow_remote_input: bool,
    pub audio_enabled: bool,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            fps: 30,
            quality: 75,
            scale: 1.0,
            monitor: 0,
            adaptive: true,
            allow_remote_input: false,
            audio_enabled: false,
        }
    }
}

pub struct SharedServerState {
    pub frame_tx: broadcast::Sender<Arc<Vec<u8>>>,
    pub audio_tx: broadcast::Sender<Arc<Vec<u8>>>,
    pub config: Mutex<StreamConfig>,
    pub lang_code: Mutex<String>,
    pub monitors: Mutex<Vec<MonitorInfo>>,
    pub active_bounds: Mutex<(i32, i32, u32, u32)>,
    pub active_clients: Arc<AtomicUsize>,
    pub client_epoch: AtomicU64,
    pub last_client_rtt_ms: AtomicU32,
    pub audio_enabled_flag: Arc<AtomicBool>,
    pub running: AtomicBool,
    pub logs: Mutex<Vec<String>>,
}

impl SharedServerState {
    pub fn push_log(&self, msg: impl Into<String>) {
        let mut logs = self.logs.lock().unwrap();
        logs.push(msg.into());
        if logs.len() > 100 {
            let drain_count = logs.len() - 100;
            logs.drain(0..drain_count);
        }
    }

    pub fn sync_config(&self, new_cfg: StreamConfig) {
        self.audio_enabled_flag
            .store(new_cfg.audio_enabled, Ordering::Relaxed);
        if let Ok(mut cfg) = self.config.lock() {
            *cfg = new_cfg;
        }
        self.client_epoch.fetch_add(1, Ordering::Relaxed);
    }

    pub fn set_lang(&self, code: &str) {
        if let Ok(mut l) = self.lang_code.lock() {
            *l = code.to_string();
        }
    }
}

pub struct RunningServer {
    pub state: Arc<SharedServerState>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    stop_flag: Arc<AtomicBool>,
    mdns: Option<MdnsAdvertiser>,
    pub port: u16,
    pub mdns_active: bool,
}

impl RunningServer {
    pub fn stop(mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        self.state.running.store(false, Ordering::SeqCst);
        if let Some(mdns) = self.mdns.take() {
            mdns.stop();
        }
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        self.state.push_log("Broadcast stopped.");
    }
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    monitors: Vec<MonitorInfo>,
    config: StreamConfig,
    clients: usize,
    lang: String,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMsg {
    Hello {
        monitors: Vec<MonitorInfo>,
        config: StreamConfig,
        lang: String,
    },
    Pong {
        t: u64,
    },
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMsg {
    Ping {
        t: u64,
        rtt: Option<u32>,
    },
    Config {
        fps: Option<u32>,
        quality: Option<u8>,
        scale: Option<f32>,
        monitor: Option<usize>,
        adaptive: Option<bool>,
    },
    Input(RemoteInputEvent),
}

pub fn detect_local_ip() -> String {
    local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

pub fn probe_monitors(test_pattern: bool) -> Result<Vec<MonitorInfo>, String> {
    let capturer = Capturer::new(0, test_pattern, 1280, 720)?;
    Ok(capturer.list_monitors())
}

pub fn start_server(
    port: u16,
    initial_config: StreamConfig,
    test_pattern: bool,
    lang_code: String,
) -> Result<RunningServer, String> {
    // Verify TCP port can be bound synchronously before spawning threads
    let std_listener = std::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port)))
        .map_err(|e| format!("Cannot bind port {port}: {e}"))?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("Non-blocking socket error: {e}"))?;

    // Initialize Capturer inside the capture thread so !Send platform handles (Windows HMONITOR)
    // never cross thread boundaries.
    let initial_monitor = initial_config.monitor;
    let (init_tx, init_rx) =
        std::sync::mpsc::channel::<Result<(Vec<MonitorInfo>, usize, (i32, i32, u32, u32)), String>>();
    let (state_tx, state_rx) =
        std::sync::mpsc::channel::<(Arc<SharedServerState>, Arc<AtomicBool>)>();

    std::thread::spawn(move || {
        let mut capturer = match Capturer::new(initial_monitor, test_pattern, 1280, 720) {
            Ok(c) => c,
            Err(e) => {
                let _ = init_tx.send(Err(e));
                return;
            }
        };

        let monitors = capturer.list_monitors();
        let active_monitor = capturer.active_monitor();
        let initial_bounds = capturer.active_monitor_bounds();
        if init_tx
            .send(Ok((monitors, active_monitor, initial_bounds)))
            .is_err()
        {
            return;
        }

        let Ok((capture_state, capture_stop)) = state_rx.recv() else {
            return;
        };

        let mut seq: u32 = 0;
        let mut prev_frame: Option<(u32, u32, Vec<u8>)> = None;
        let mut last_epoch: u64 = u64::MAX;
        let mut last_scale: f32 = -1.0;
        let mut last_full_send = Instant::now();
        let mut abr_quality_offset: i16 = 0;
        let mut abr_fps_cap: u32 = 60;
        let mut last_abr_adjust = Instant::now();

        while !capture_stop.load(Ordering::Relaxed) {
            let clients = capture_state.active_clients.load(Ordering::Relaxed);
            if clients == 0 {
                prev_frame = None;
                std::thread::sleep(Duration::from_millis(80));
                continue;
            }

            let cfg = capture_state.config.lock().unwrap().clone();
            if capturer.active_monitor() != cfg.monitor {
                capturer.set_monitor(cfg.monitor);
                prev_frame = None;
                let bounds = capturer.active_monitor_bounds();
                if let Ok(mut b) = capture_state.active_bounds.lock() {
                    *b = bounds;
                }
            }

            // Adaptive Bitrate / Quality (ABR) based on measured client RTT
            if cfg.adaptive && last_abr_adjust.elapsed() >= Duration::from_secs(2) {
                last_abr_adjust = Instant::now();
                let rtt = capture_state.last_client_rtt_ms.load(Ordering::Relaxed);
                if rtt > 120 {
                    abr_quality_offset = (abr_quality_offset - 8).max(-40);
                    abr_fps_cap = (abr_fps_cap.saturating_sub(5)).max(15);
                } else if rtt > 75 {
                    abr_quality_offset = (abr_quality_offset - 4).max(-30);
                } else if rtt < 45 {
                    abr_quality_offset = (abr_quality_offset + 5).min(0);
                    abr_fps_cap = (abr_fps_cap + 5).min(60);
                }
            } else if !cfg.adaptive {
                abr_quality_offset = 0;
                abr_fps_cap = 60;
            }

            let eff_quality = (cfg.quality as i16 + abr_quality_offset).clamp(30, 95) as u8;
            let eff_fps = cfg.fps.min(abr_fps_cap).max(1);

            let frame_start = Instant::now();
            match capturer.capture_frame() {
                Ok(frame) => {
                    let cur_epoch = capture_state.client_epoch.load(Ordering::Relaxed);
                    let force_full = prev_frame.is_none()
                        || cur_epoch != last_epoch
                        || (cfg.scale - last_scale).abs() > 0.01
                        || last_full_send.elapsed() >= Duration::from_secs(3);

                    let diff = if force_full {
                        FrameDiff::FullFrame
                    } else if let Some((pw, ph, ref prev_rgba)) = prev_frame {
                        if pw == frame.width && ph == frame.height {
                            encoder::compute_frame_diff(
                                prev_rgba,
                                &frame.rgba,
                                frame.width,
                                frame.height,
                            )
                        } else {
                            FrameDiff::FullFrame
                        }
                    } else {
                        FrameDiff::FullFrame
                    };

                    match diff {
                        FrameDiff::Unchanged => {
                            // Zero pixels changed — skip encoding and sending completely!
                        }
                        FrameDiff::DirtyRect { x, y, w, h } => {
                            match encoder::encode_tile_packet(
                                &frame.rgba,
                                frame.width,
                                frame.height,
                                x,
                                y,
                                w,
                                h,
                                cfg.scale,
                                eff_quality,
                            ) {
                                Ok(packet) => {
                                    let _ = capture_state.frame_tx.send(Arc::new(packet));
                                    prev_frame = Some((frame.width, frame.height, frame.rgba));
                                }
                                Err(e) => {
                                    capture_state.push_log(format!("Tile encode error: {e}"));
                                }
                            }
                        }
                        FrameDiff::FullFrame => {
                            seq = seq.wrapping_add(1);
                            match encoder::encode_frame_packet(
                                &frame.rgba,
                                frame.width,
                                frame.height,
                                cfg.scale,
                                eff_quality,
                                seq,
                            ) {
                                Ok(packet) => {
                                    let _ = capture_state.frame_tx.send(Arc::new(packet));
                                    prev_frame = Some((frame.width, frame.height, frame.rgba));
                                    last_epoch = cur_epoch;
                                    last_scale = cfg.scale;
                                    last_full_send = Instant::now();
                                }
                                Err(e) => {
                                    capture_state.push_log(format!("Encode error: {e}"));
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    capture_state.push_log(format!("Capture error: {e}"));
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }
            }

            let target_duration = Duration::from_secs_f64(1.0 / eff_fps as f64);
            let elapsed = frame_start.elapsed();
            if elapsed < target_duration {
                std::thread::sleep(target_duration - elapsed);
            }
        }
    });

    let (monitors, active_monitor, initial_bounds) = init_rx
        .recv()
        .map_err(|_| "Capture thread initialization failed".to_string())??;

    let mut cfg = initial_config;
    cfg.fps = cfg.fps.clamp(1, 60);
    cfg.quality = cfg.quality.clamp(20, 98);
    cfg.scale = cfg.scale.clamp(0.25, 1.0);
    cfg.monitor = active_monitor;

    let (frame_tx, _) = broadcast::channel::<Arc<Vec<u8>>>(4);
    let (audio_tx, _) = broadcast::channel::<Arc<Vec<u8>>>(16);
    let stop_flag = Arc::new(AtomicBool::new(false));
    let active_clients = Arc::new(AtomicUsize::new(0));
    let audio_enabled_flag = Arc::new(AtomicBool::new(cfg.audio_enabled));

    let state = Arc::new(SharedServerState {
        frame_tx,
        audio_tx: audio_tx.clone(),
        config: Mutex::new(cfg),
        lang_code: Mutex::new(lang_code),
        monitors: Mutex::new(monitors),
        active_bounds: Mutex::new(initial_bounds),
        active_clients: Arc::clone(&active_clients),
        client_epoch: AtomicU64::new(1),
        last_client_rtt_ms: AtomicU32::new(10),
        audio_enabled_flag: Arc::clone(&audio_enabled_flag),
        running: AtomicBool::new(true),
        logs: Mutex::new(Vec::new()),
    });

    let ip = detect_local_ip();
    let mdns = MdnsAdvertiser::start(&ip, port).ok();
    let mdns_active = mdns.is_some();

    state.push_log(format!(
        "Server started on http://{ip}:{port}/{}",
        if mdns_active {
            format!(" (mDNS: http://{MDNS_HOSTNAME}:{port}/)")
        } else {
            String::new()
        }
    ));

    // Start system audio loopback capture thread (active only when audio_enabled & clients > 0)
    audio::spawn_audio_thread(
        audio_tx,
        audio_enabled_flag,
        active_clients,
        Arc::clone(&stop_flag),
    );

    state_tx
        .send((Arc::clone(&state), Arc::clone(&stop_flag)))
        .map_err(|_| "Capture thread terminated unexpectedly".to_string())?;

    // Tokio HTTP + WebSocket server thread
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let server_state = Arc::clone(&state);
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to create Tokio runtime");

        rt.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(std_listener)
                .expect("Failed to convert TcpListener");

            let cors = CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any);

            let app = Router::new()
                .route("/", get(root_handler))
                .route("/style.css", get(style_handler))
                .route("/app.js", get(app_js_handler))
                .route("/health", get(health_handler))
                .route("/ws", get(ws_handler))
                .layer(cors)
                .with_state(Arc::clone(&server_state));

            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = shutdown_rx.await;
                })
                .await;

            server_state.running.store(false, Ordering::SeqCst);
        });
    });

    Ok(RunningServer {
        state,
        shutdown_tx: Some(shutdown_tx),
        stop_flag,
        mdns,
        port,
        mdns_active,
    })
}

const WEB_INDEX_HTML: &str = include_str!("../../web/index.html");
const WEB_STYLE_CSS: &str = include_str!("../../web/style.css");
const WEB_APP_JS: &str = include_str!("../../web/app.js");

async fn root_handler() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    headers.insert(
        header::HeaderName::from_static("access-control-allow-private-network"),
        HeaderValue::from_static("true"),
    );
    (headers, WEB_INDEX_HTML)
}

async fn style_handler() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/css; charset=utf-8"),
    );
    (headers, WEB_STYLE_CSS)
}

async fn app_js_handler() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/javascript; charset=utf-8"),
    );
    (headers, WEB_APP_JS)
}

async fn health_handler(State(state): State<Arc<SharedServerState>>) -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::HeaderName::from_static("access-control-allow-private-network"),
        HeaderValue::from_static("true"),
    );

    let body = HealthResponse {
        status: "ok",
        monitors: state.monitors.lock().unwrap().clone(),
        config: state.config.lock().unwrap().clone(),
        clients: state.active_clients.load(Ordering::Relaxed),
        lang: state.lang_code.lock().unwrap().clone(),
    };

    (headers, Json(body))
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<SharedServerState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<SharedServerState>) {
    let count = state.active_clients.fetch_add(1, Ordering::SeqCst) + 1;
    // Force an immediate full frame for the newly connected receiver
    state.client_epoch.fetch_add(1, Ordering::Relaxed);
    state.push_log(format!("Receiver connected ({count} active)"));

    let (mut ws_tx, mut ws_rx) = socket.split();

    let hello = ServerMsg::Hello {
        monitors: state.monitors.lock().unwrap().clone(),
        config: state.config.lock().unwrap().clone(),
        lang: state.lang_code.lock().unwrap().clone(),
    };
    if let Ok(json) = serde_json::to_string(&hello) {
        let _ = ws_tx.send(Message::Text(json.into())).await;
    }

    let mut frame_rx = state.frame_tx.subscribe();
    let mut audio_rx = state.audio_tx.subscribe();
    let (ctrl_tx, mut ctrl_rx) = tokio::sync::mpsc::channel::<String>(16);

    let send_task = tokio::spawn(async move {
        loop {
            tokio::select! {
                Some(ctrl_json) = ctrl_rx.recv() => {
                    if ws_tx.send(Message::Text(ctrl_json.into())).await.is_err() {
                        break;
                    }
                }
                res = frame_rx.recv() => {
                    match res {
                        Ok(packet) => {
                            if ws_tx.send(Message::Binary((*packet).clone().into())).await.is_err() {
                                break;
                            }
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => break,
                    }
                }
                res = audio_rx.recv() => {
                    match res {
                        Ok(packet) => {
                            if ws_tx.send(Message::Binary((*packet).clone().into())).await.is_err() {
                                break;
                            }
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => {}
                    }
                }
            }
        }
    });

    while let Some(Ok(msg)) = ws_rx.next().await {
        match msg {
            Message::Text(text) => {
                if let Ok(parsed) = serde_json::from_str::<ClientMsg>(&text) {
                    match parsed {
                        ClientMsg::Ping { t, rtt } => {
                            if let Some(ms) = rtt {
                                state.last_client_rtt_ms.store(ms, Ordering::Relaxed);
                            }
                            if let Ok(json) = serde_json::to_string(&ServerMsg::Pong { t }) {
                                let _ = ctrl_tx.try_send(json);
                            }
                        }
                        ClientMsg::Config {
                            fps,
                            quality,
                            scale,
                            monitor,
                            adaptive,
                        } => {
                            let updated = {
                                let mut cfg = state.config.lock().unwrap();
                                if let Some(v) = fps {
                                    cfg.fps = v.clamp(1, 60);
                                }
                                if let Some(v) = quality {
                                    cfg.quality = v.clamp(20, 98);
                                }
                                if let Some(v) = scale {
                                    cfg.scale = v.clamp(0.25, 1.0);
                                }
                                if let Some(v) = monitor {
                                    let max = state.monitors.lock().unwrap().len().saturating_sub(1);
                                    cfg.monitor = v.min(max);
                                }
                                if let Some(v) = adaptive {
                                    cfg.adaptive = v;
                                }
                                cfg.clone()
                            };
                            state.client_epoch.fetch_add(1, Ordering::Relaxed);
                            let reply = ServerMsg::Hello {
                                monitors: state.monitors.lock().unwrap().clone(),
                                config: updated,
                                lang: state.lang_code.lock().unwrap().clone(),
                            };
                            if let Ok(json) = serde_json::to_string(&reply) {
                                let _ = ctrl_tx.try_send(json);
                            }
                        }
                        ClientMsg::Input(ev) => {
                            let allowed = state
                                .config
                                .lock()
                                .map(|c| c.allow_remote_input)
                                .unwrap_or(false);
                            if allowed {
                                let bounds = state
                                    .active_bounds
                                    .lock()
                                    .map(|b| *b)
                                    .unwrap_or((0, 0, 1920, 1080));
                                input::handle_remote_input(ev, bounds);
                            }
                        }
                    }
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    send_task.abort();
    let remaining = state.active_clients.fetch_sub(1, Ordering::SeqCst) - 1;
    state.push_log(format!("Receiver disconnected ({remaining} active)"));
}
