use std::{
    net::SocketAddr,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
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

use crate::capture::{Capturer, MonitorInfo};
use crate::encoder;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamConfig {
    pub fps: u32,
    pub quality: u8,
    pub scale: f32,
    pub monitor: usize,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            fps: 30,
            quality: 75,
            scale: 1.0,
            monitor: 0,
        }
    }
}

pub struct SharedServerState {
    pub frame_tx: broadcast::Sender<Arc<Vec<u8>>>,
    pub config: Mutex<StreamConfig>,
    pub monitors: Mutex<Vec<MonitorInfo>>,
    pub active_clients: AtomicUsize,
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
}

pub struct RunningServer {
    pub state: Arc<SharedServerState>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    stop_flag: Arc<AtomicBool>,
    pub port: u16,
}

impl RunningServer {
    pub fn stop(mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        self.state.running.store(false, Ordering::SeqCst);
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        self.state.push_log("Diffusion arrêtée.");
    }
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    monitors: Vec<MonitorInfo>,
    config: StreamConfig,
    clients: usize,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMsg {
    Hello {
        monitors: Vec<MonitorInfo>,
        config: StreamConfig,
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
    },
    Config {
        fps: Option<u32>,
        quality: Option<u8>,
        scale: Option<f32>,
        monitor: Option<usize>,
    },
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
) -> Result<RunningServer, String> {
    // Verify TCP port can be bound synchronously before spawning threads
    let std_listener = std::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port)))
        .map_err(|e| format!("Impossible d'ouvrir le port {port} : {e}"))?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("Erreur socket non-bloquant : {e}"))?;

    // Initialize Capturer inside the capture thread so !Send platform handles (e.g. Windows HMONITOR)
    // never cross thread boundaries.
    let initial_monitor = initial_config.monitor;
    let (init_tx, init_rx) =
        std::sync::mpsc::channel::<Result<(Vec<MonitorInfo>, usize), String>>();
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
        if init_tx.send(Ok((monitors, active_monitor))).is_err() {
            return;
        }

        let Ok((capture_state, capture_stop)) = state_rx.recv() else {
            return;
        };

        let mut seq: u32 = 0;
        while !capture_stop.load(Ordering::Relaxed) {
            let clients = capture_state.active_clients.load(Ordering::Relaxed);
            if clients == 0 {
                std::thread::sleep(Duration::from_millis(80));
                continue;
            }

            let cfg = capture_state.config.lock().unwrap().clone();
            if capturer.active_monitor() != cfg.monitor {
                capturer.set_monitor(cfg.monitor);
            }

            let frame_start = Instant::now();
            match capturer.capture_frame() {
                Ok(frame) => {
                    seq = seq.wrapping_add(1);
                    match encoder::encode_frame_packet(
                        &frame.rgba,
                        frame.width,
                        frame.height,
                        cfg.scale,
                        cfg.quality,
                        seq,
                    ) {
                        Ok(packet) => {
                            let _ = capture_state.frame_tx.send(Arc::new(packet));
                        }
                        Err(e) => {
                            capture_state.push_log(format!("Erreur encodage : {e}"));
                        }
                    }
                }
                Err(e) => {
                    capture_state.push_log(format!("Erreur capture : {e}"));
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }
            }

            let target_duration = Duration::from_secs_f64(1.0 / cfg.fps.max(1) as f64);
            let elapsed = frame_start.elapsed();
            if elapsed < target_duration {
                std::thread::sleep(target_duration - elapsed);
            }
        }
    });

    let (monitors, active_monitor) = init_rx
        .recv()
        .map_err(|_| "Échec d'initialisation du thread de capture".to_string())??;

    let mut cfg = initial_config;
    cfg.fps = cfg.fps.clamp(1, 60);
    cfg.quality = cfg.quality.clamp(20, 98);
    cfg.scale = cfg.scale.clamp(0.25, 1.0);
    cfg.monitor = active_monitor;

    let (frame_tx, _) = broadcast::channel::<Arc<Vec<u8>>>(2);
    let stop_flag = Arc::new(AtomicBool::new(false));

    let state = Arc::new(SharedServerState {
        frame_tx,
        config: Mutex::new(cfg),
        monitors: Mutex::new(monitors),
        active_clients: AtomicUsize::new(0),
        running: AtomicBool::new(true),
        logs: Mutex::new(Vec::new()),
    });

    let ip = detect_local_ip();
    state.push_log(format!(
        "Serveur démarré sur {ip}:{port}{}",
        if test_pattern { " (mire de test)" } else { "" }
    ));

    state_tx
        .send((Arc::clone(&state), Arc::clone(&stop_flag)))
        .map_err(|_| "Le thread de capture s'est arrêté de manière inattendue".to_string())?;

    // Tokio HTTP + WebSocket server thread
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let server_state = Arc::clone(&state);
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Impossible de créer le runtime Tokio");

        rt.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(std_listener)
                .expect("Erreur conversion TcpListener");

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
        port,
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
    state.push_log(format!("Récepteur connecté ({count} actif(s))"));

    let (mut ws_tx, mut ws_rx) = socket.split();

    let hello = ServerMsg::Hello {
        monitors: state.monitors.lock().unwrap().clone(),
        config: state.config.lock().unwrap().clone(),
    };
    if let Ok(json) = serde_json::to_string(&hello) {
        let _ = ws_tx.send(Message::Text(json.into())).await;
    }

    let mut frame_rx = state.frame_tx.subscribe();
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
            }
        }
    });

    while let Some(Ok(msg)) = ws_rx.next().await {
        match msg {
            Message::Text(text) => {
                if let Ok(parsed) = serde_json::from_str::<ClientMsg>(&text) {
                    match parsed {
                        ClientMsg::Ping { t } => {
                            if let Ok(json) = serde_json::to_string(&ServerMsg::Pong { t }) {
                                let _ = ctrl_tx.try_send(json);
                            }
                        }
                        ClientMsg::Config {
                            fps,
                            quality,
                            scale,
                            monitor,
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
                                cfg.clone()
                            };
                            let reply = ServerMsg::Hello {
                                monitors: state.monitors.lock().unwrap().clone(),
                                config: updated,
                            };
                            if let Ok(json) = serde_json::to_string(&reply) {
                                let _ = ctrl_tx.try_send(json);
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
    state.push_log(format!("Récepteur déconnecté ({remaining} actif(s))"));
}
