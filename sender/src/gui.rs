use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use qrcode::QrCode;

use crate::autostart::{is_login_autostart_enabled, set_login_autostart, AppSettings};
use crate::capture::MonitorInfo;
use crate::i18n::{Lang, Strings};
use crate::mdns::MDNS_HOSTNAME;
use crate::server::{detect_local_ip, probe_monitors, start_server, RunningServer, StreamConfig};
use crate::tray::{load_app_icon_rgba, TrayAction, TrayController};
use crate::updater::{
    check_now_async, restart_into_new_version, start_background_updater, UpdateStatus,
    CURRENT_VERSION,
};
use crate::virtual_display::{
    create_virtual_display, detect_status, remove_virtual_display, VirtualDisplayPosition,
    VirtualDisplayStatus,
};

pub struct ScreenLanApp {
    lang: Lang,
    settings: AppSettings,
    login_autostart: bool,
    tray: Option<TrayController>,
    allow_close: bool,
    update_status: Arc<Mutex<UpdateStatus>>,
    local_ip: String,
    port_text: String,
    config: StreamConfig,
    test_pattern: bool,
    monitors: Vec<MonitorInfo>,
    server: Option<RunningServer>,
    status_error: Option<String>,
    copied_feedback: Option<(String, std::time::Instant)>,
    logs_cache: Vec<String>,
    vdisp_status: VirtualDisplayStatus,
    vdisp_res_index: usize,
    vdisp_pos: VirtualDisplayPosition,
    vdisp_feedback: Option<String>,
}

const VDISP_PRESETS: &[(u32, u32, &str)] = &[
    (1280, 720, "1280x720 (HD)"),
    (1600, 900, "1600x900"),
    (1920, 1080, "1920x1080 (Full HD)"),
    (2560, 1440, "2560x1440 (QHD)"),
];

impl ScreenLanApp {
    pub fn new(
        initial_port: u16,
        initial_config: StreamConfig,
        test_pattern: bool,
        auto_start: bool,
    ) -> Self {
        let lang = Lang::load();
        let settings = AppSettings::load();
        let login_autostart = is_login_autostart_enabled();
        let tray = TrayController::new(lang.strings());
        let update_status = Arc::new(Mutex::new(UpdateStatus::Idle));
        start_background_updater(Arc::clone(&update_status));

        let local_ip = detect_local_ip();
        let (monitors, status_error) = match probe_monitors(test_pattern) {
            Ok(list) => (list, None),
            Err(err) => (Vec::new(), Some(err)),
        };

        let mut config = initial_config;
        if !monitors.is_empty() && config.monitor >= monitors.len() {
            config.monitor = 0;
        }

        let mut app = Self {
            lang,
            settings,
            login_autostart,
            tray,
            allow_close: false,
            update_status,
            local_ip,
            port_text: initial_port.to_string(),
            config,
            test_pattern,
            monitors,
            server: None,
            status_error,
            copied_feedback: None,
            logs_cache: vec![lang.strings().ready_log.to_string()],
            vdisp_status: detect_status(),
            vdisp_res_index: 2, // 1920x1080 default
            vdisp_pos: VirtualDisplayPosition::RightOfPrimary,
            vdisp_feedback: None,
        };

        if auto_start {
            app.toggle_streaming();
        }
        app
    }

    fn refresh_monitors(&mut self) {
        self.local_ip = detect_local_ip();
        self.vdisp_status = detect_status();
        match probe_monitors(self.test_pattern) {
            Ok(list) => {
                if self.config.monitor >= list.len() {
                    self.config.monitor = 0;
                }
                self.monitors = list;
                self.status_error = None;
            }
            Err(err) => {
                self.status_error = Some(err);
            }
        }
    }

    fn toggle_streaming(&mut self) {
        let t = self.lang.strings();
        if let Some(srv) = self.server.take() {
            srv.stop();
            self.logs_cache.push(t.stopped_log.to_string());
            return;
        }

        let port: u16 = match self.port_text.trim().parse() {
            Ok(p) if p > 0 => p,
            _ => {
                self.status_error = Some(t.invalid_port_err.to_string());
                return;
            }
        };
        if self.settings.port != port {
            self.settings.port = port;
            self.settings.save();
        }

        self.local_ip = detect_local_ip();
        match start_server(
            port,
            self.config.clone(),
            self.test_pattern,
            self.lang.code().to_string(),
        ) {
            Ok(srv) => {
                self.monitors = srv.state.monitors.lock().unwrap().clone();
                self.config = srv.state.config.lock().unwrap().clone();
                self.server = Some(srv);
                self.status_error = None;
            }
            Err(err) => {
                self.status_error = Some(err);
            }
        }
    }

    fn sync_live_config(&self) {
        if let Some(srv) = &self.server {
            srv.state.sync_config(self.config.clone());
        }
    }

    fn open_os_display_settings() {
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", "ms-settings:display"])
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.Displays-Settings.extension")
                .spawn();
        }
        #[cfg(target_os = "linux")]
        {
            let _ = std::process::Command::new("gnome-control-center")
                .arg("display")
                .spawn();
        }
    }
}

/// Paint a crisp vector QR code inside `ui` for the given URL.
fn draw_qr_code(ui: &mut egui::Ui, data: &str, size_px: f32) {
    let Ok(code) = QrCode::new(data.as_bytes()) else {
        return;
    };
    let width = code.width();
    let quiet = 2usize;
    let total = width + quiet * 2;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size_px), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), Color32::WHITE);

    let cell = size_px / total as f32;
    let dark = Color32::from_rgb(11, 15, 25);

    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == qrcode::Color::Dark {
                let min = Pos2::new(
                    rect.left() + (x + quiet) as f32 * cell,
                    rect.top() + (y + quiet) as f32 * cell,
                );
                let cell_rect = Rect::from_min_size(min, Vec2::splat(cell.ceil()));
                ui.painter().rect_filled(cell_rect, 0.0, dark);
            }
        }
    }
}

/// Custom frameless dark title bar with crisp vector minimize/close icons.
fn draw_title_bar(
    ctx: &egui::Context,
    t: &Strings,
    is_running: bool,
    clients_count: usize,
    has_tray_minimize: bool,
) -> bool {
    let mut close_requested = false;

    egui::TopBottomPanel::top("custom_title_bar")
        .exact_height(40.0)
        .frame(
            egui::Frame::new()
                .fill(Color32::from_rgb(15, 21, 35))
                .stroke(Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                ))
                .inner_margin(egui::Margin::symmetric(12, 0)),
        )
        .show(ctx, |ui| {
            ui.style_mut().interaction.selectable_labels = false;

            let full_rect = ui.max_rect();
            let buttons_width = 72.0;
            let drag_rect = Rect::from_min_max(
                full_rect.min,
                Pos2::new(
                    (full_rect.right() - buttons_width).max(full_rect.left()),
                    full_rect.bottom(),
                ),
            );
            let drag_resp = ui.interact(
                drag_rect,
                ui.id().with("title_bar_drag"),
                Sense::click_and_drag(),
            );
            if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }

            ui.horizontal_centered(|ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(56, 189, 248))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(6, 2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("SL")
                                .size(11.5)
                                .strong()
                                .color(Color32::from_rgb(8, 47, 73)),
                        );
                    });

                ui.add_space(6.0);
                ui.label(
                    RichText::new(t.app_title)
                        .size(13.5)
                        .strong()
                        .color(Color32::from_rgb(241, 245, 249)),
                );
                ui.label(
                    RichText::new(format!("v{CURRENT_VERSION}"))
                        .size(11.0)
                        .color(Color32::from_rgb(100, 116, 139)),
                );

                ui.add_space(8.0);
                let (dot_color, pill_bg, pill_fg, pill_text) = if is_running {
                    (
                        Color32::from_rgb(34, 197, 94),
                        Color32::from_rgba_unmultiplied(34, 197, 94, 34),
                        Color32::from_rgb(74, 222, 128),
                        format!("{} ({clients_count})", t.status_streaming),
                    )
                } else {
                    (
                        Color32::from_rgb(148, 163, 184),
                        Color32::from_rgba_unmultiplied(148, 163, 184, 24),
                        Color32::from_rgb(148, 163, 184),
                        t.status_stopped.to_string(),
                    )
                };

                egui::Frame::new()
                    .fill(pill_bg)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            ui.painter()
                                .circle_filled(dot_rect.center(), 3.5, dot_color);
                            ui.label(RichText::new(pill_text).size(11.0).strong().color(pill_fg));
                        });
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (close_rect, close_resp) =
                        ui.allocate_exact_size(Vec2::new(28.0, 26.0), Sense::click());
                    if close_resp.hovered() {
                        ui.painter().rect_filled(
                            close_rect,
                            CornerRadius::same(6),
                            Color32::from_rgb(220, 38, 38),
                        );
                    }
                    let x_color = if close_resp.hovered() {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(203, 213, 225)
                    };
                    let c = close_rect.center();
                    let r = 4.5_f32;
                    let stroke = Stroke::new(1.8_f32, x_color);
                    ui.painter().line_segment(
                        [Pos2::new(c.x - r, c.y - r), Pos2::new(c.x + r, c.y + r)],
                        stroke,
                    );
                    ui.painter().line_segment(
                        [Pos2::new(c.x + r, c.y - r), Pos2::new(c.x - r, c.y + r)],
                        stroke,
                    );
                    if close_resp.on_hover_text(t.close_tooltip).clicked() {
                        if has_tray_minimize {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                        } else {
                            close_requested = true;
                        }
                    }

                    ui.add_space(4.0);

                    let (min_rect, min_resp) =
                        ui.allocate_exact_size(Vec2::new(28.0, 26.0), Sense::click());
                    if min_resp.hovered() {
                        ui.painter().rect_filled(
                            min_rect,
                            CornerRadius::same(6),
                            Color32::from_rgb(39, 52, 78),
                        );
                    }
                    let mc = min_rect.center();
                    ui.painter().line_segment(
                        [
                            Pos2::new(mc.x - 5.0, mc.y + 1.0),
                            Pos2::new(mc.x + 5.0, mc.y + 1.0),
                        ],
                        Stroke::new(1.8_f32, Color32::from_rgb(203, 213, 225)),
                    );
                    if min_resp.on_hover_text(t.minimize_tooltip).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });
        });

    close_requested
}

fn setup_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(11, 15, 25);
    visuals.window_fill = Color32::from_rgb(11, 15, 25);
    visuals.extreme_bg_color = Color32::from_rgb(28, 38, 59);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(28, 38, 59);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 56, 84);
    visuals.widgets.active.bg_fill = Color32::from_rgb(56, 189, 248);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(28, 38, 59);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(42, 56, 84);
    visuals.selection.bg_fill = Color32::from_rgb(14, 165, 233);
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(125, 211, 252));
    ctx.set_visuals(visuals);
}

impl eframe::App for ScreenLanApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(srv) = self.server.take() {
            srv.stop();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keep polling at ~4 Hz for tray menu events, server logs, and update status
        ctx.request_repaint_after(Duration::from_millis(250));

        // Handle System Tray events (Show / Toggle Broadcast / Quit)
        if let Some(action) = self.tray.as_ref().and_then(|tr| tr.poll_action()) {
            match action {
                TrayAction::ShowWindow => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayAction::ToggleBroadcast => {
                    self.toggle_streaming();
                }
                TrayAction::Quit => {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        // Intercept OS close (Alt+F4 / taskbar close) when minimize-to-tray is active
        let has_tray_minimize = self.tray.is_some() && self.settings.minimize_to_tray;
        if ctx.input(|i| i.viewport().close_requested()) && has_tray_minimize && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let (is_running, clients_count, active_port, mdns_active) =
            if let Some(srv) = &self.server {
                let running = srv.state.running.load(Ordering::Relaxed);
                let clients = srv.state.active_clients.load(Ordering::Relaxed);
                if let Ok(logs) = srv.state.logs.lock() {
                    self.logs_cache = logs.clone();
                }
                (running, clients, srv.port, srv.mdns_active)
            } else {
                (
                    false,
                    0,
                    self.port_text.trim().parse().unwrap_or(9876),
                    false,
                )
            };

        if let Some((_, since)) = &self.copied_feedback {
            if since.elapsed() > Duration::from_secs(2) {
                self.copied_feedback = None;
            }
        }

        let t = self.lang.strings();
        let update_state = self
            .update_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or(UpdateStatus::Idle);

        if draw_title_bar(ctx, t, is_running, clients_count, has_tray_minimize) {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let card_frame = egui::Frame::new()
            .fill(Color32::from_rgb(19, 26, 42))
            .stroke(Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            ))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::same(14));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(11, 15, 25))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // --- Silent Auto-Update Banner ---
                    match &update_state {
                        UpdateStatus::Checking => {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(148, 163, 184, 24))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(t.checking_updates)
                                            .size(12.0)
                                            .color(Color32::from_rgb(203, 213, 225)),
                                    );
                                });
                            ui.add_space(8.0);
                        }
                        UpdateStatus::UpToDate => {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(34, 197, 94, 20))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(format!("{} (v{CURRENT_VERSION})", t.up_to_date))
                                            .size(12.0)
                                            .color(Color32::from_rgb(134, 239, 172)),
                                    );
                                });
                            ui.add_space(8.0);
                        }
                        UpdateStatus::Downloading(ver) => {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(56, 189, 248, 28))
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    Color32::from_rgba_unmultiplied(56, 189, 248, 90),
                                ))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(format!("{} ({ver})", t.update_downloading))
                                            .size(12.0)
                                            .color(Color32::from_rgb(125, 211, 252)),
                                    );
                                });
                            ui.add_space(10.0);
                        }
                        UpdateStatus::ReadyToRestart(ver) => {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(34, 197, 94, 30))
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    Color32::from_rgba_unmultiplied(34, 197, 94, 110),
                                ))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {ver}",
                                                t.update_ready_prefix
                                            ))
                                            .size(12.5)
                                            .strong()
                                            .color(Color32::from_rgb(74, 222, 128)),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui.button(t.restart_now).clicked() {
                                                    if let Some(srv) = self.server.take() {
                                                        srv.stop();
                                                    }
                                                    if let Err(err) = restart_into_new_version() {
                                                        self.status_error = Some(err);
                                                    }
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(10.0);
                        }
                        UpdateStatus::Idle => {}
                    }

                    // --- Connection Info + QR Code Card ---
                    card_frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let endpoint = format!("{}:{}", self.local_ip, active_port);
                        let direct_url = format!("http://{}:{}/", self.local_ip, active_port);
                        let mdns_url = format!("http://{MDNS_HOSTNAME}:{active_port}/");

                        ui.horizontal(|ui| {
                            // Left column: IP, URLs, Copy buttons
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(t.connection_card_title)
                                        .size(11.0)
                                        .strong()
                                        .color(Color32::from_rgb(148, 163, 184)),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(&endpoint)
                                        .font(FontId::monospace(20.0))
                                        .strong()
                                        .color(Color32::from_rgb(56, 189, 248)),
                                );
                                ui.add_space(6.0);

                                ui.horizontal(|ui| {
                                    if ui.button(t.copy_link).clicked() {
                                        ctx.copy_text(direct_url.clone());
                                        self.copied_feedback = Some((
                                            t.link_copied.to_string(),
                                            std::time::Instant::now(),
                                        ));
                                    }
                                    if ui.button(t.copy_ip).clicked() {
                                        ctx.copy_text(self.local_ip.clone());
                                        self.copied_feedback = Some((
                                            t.ip_copied.to_string(),
                                            std::time::Instant::now(),
                                        ));
                                    }
                                });

                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(t.direct_lan_label)
                                            .size(11.5)
                                            .color(Color32::from_rgb(148, 163, 184)),
                                    );
                                    ui.hyperlink_to(
                                        RichText::new(&direct_url)
                                            .size(11.5)
                                            .color(Color32::from_rgb(74, 222, 128)),
                                        &direct_url,
                                    );
                                });

                                if mdns_active || !is_running {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(t.mdns_label)
                                                .size(11.5)
                                                .color(Color32::from_rgb(148, 163, 184)),
                                        );
                                        ui.hyperlink_to(
                                            RichText::new(&mdns_url)
                                                .size(11.5)
                                                .color(Color32::from_rgb(125, 211, 252)),
                                            &mdns_url,
                                        );
                                    });
                                }

                                if let Some((msg, _)) = &self.copied_feedback {
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(msg)
                                            .size(11.5)
                                            .color(Color32::from_rgb(74, 222, 128)),
                                    );
                                }
                            });

                            // Right column: QR Code
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.vertical_centered(|ui| {
                                        draw_qr_code(ui, &direct_url, 96.0);
                                        ui.add_space(3.0);
                                        ui.label(
                                            RichText::new(t.qr_caption)
                                                .size(10.0)
                                                .color(Color32::from_rgb(148, 163, 184)),
                                        );
                                    });
                                },
                            );
                        });
                    });

                    ui.add_space(10.0);

                    // --- Primary Start / Stop Button ---
                    let (btn_rect, btn_resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 42.0),
                        Sense::click(),
                    );
                    let (base_bg, hover_bg, text_color, btn_label) = if is_running {
                        (
                            Color32::from_rgb(220, 38, 38),
                            Color32::from_rgb(239, 68, 68),
                            Color32::WHITE,
                            t.stop_broadcast,
                        )
                    } else {
                        (
                            Color32::from_rgb(56, 189, 248),
                            Color32::from_rgb(14, 165, 233),
                            Color32::from_rgb(8, 47, 73),
                            t.start_broadcast,
                        )
                    };
                    let fill = if btn_resp.hovered() { hover_bg } else { base_bg };
                    ui.painter()
                        .rect_filled(btn_rect, CornerRadius::same(10), fill);
                    ui.painter().text(
                        btn_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        btn_label,
                        FontId::proportional(15.0),
                        text_color,
                    );
                    if btn_resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if btn_resp.clicked() {
                        self.toggle_streaming();
                    }

                    if let Some(err) = &self.status_error {
                        ui.add_space(8.0);
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(239, 68, 68, 35))
                            .stroke(Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(239, 68, 68, 110),
                            ))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(err)
                                        .size(12.0)
                                        .color(Color32::from_rgb(254, 202, 202)),
                                );
                            });
                    }

                    ui.add_space(10.0);

                    // --- Settings Card ---
                    card_frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(t.settings_card_title)
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add_enabled(!is_running, egui::Button::new(t.refresh_btn))
                                        .clicked()
                                    {
                                        self.refresh_monitors();
                                    }
                                    if ui.button(t.check_updates_btn).clicked() {
                                        check_now_async(Arc::clone(&self.update_status));
                                    }
                                },
                            );
                        });
                        ui.add_space(8.0);

                        let mut changed = false;
                        let mut settings_changed = false;

                        egui::Grid::new("settings_grid")
                            .num_columns(2)
                            .spacing([14.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(t.monitor_label);
                                let current_label = self
                                    .monitors
                                    .get(self.config.monitor)
                                    .map(|m| format!("{} ({}x{})", m.name, m.width, m.height))
                                    .unwrap_or_else(|| t.no_monitor.to_string());

                                egui::ComboBox::from_id_salt("monitor_combo")
                                    .selected_text(current_label)
                                    .width(280.0)
                                    .show_ui(ui, |ui| {
                                        for m in &self.monitors {
                                            let label =
                                                format!("{} ({}x{})", m.name, m.width, m.height);
                                            if ui
                                                .selectable_value(
                                                    &mut self.config.monitor,
                                                    m.index,
                                                    label,
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                                ui.end_row();

                                ui.label(t.tcp_port_label);
                                ui.add_enabled(
                                    !is_running,
                                    egui::TextEdit::singleline(&mut self.port_text)
                                        .desired_width(100.0),
                                );
                                ui.end_row();

                                ui.label(t.fps_label);
                                ui.horizontal(|ui| {
                                    for fps in [15u32, 30, 60] {
                                        if ui
                                            .selectable_value(
                                                &mut self.config.fps,
                                                fps,
                                                format!("{fps} FPS"),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                                ui.end_row();

                                ui.label(t.jpeg_quality_label);
                                if ui
                                    .add(
                                        egui::Slider::new(&mut self.config.quality, 30..=95)
                                            .suffix("%"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                ui.end_row();

                                ui.label(t.scale_label);
                                ui.horizontal(|ui| {
                                    for (val, txt) in
                                        [(0.5f32, "50%"), (0.75, "75%"), (1.0, "100%")]
                                    {
                                        let selected = (self.config.scale - val).abs() < 0.05;
                                        if ui.selectable_label(selected, txt).clicked() {
                                            self.config.scale = val;
                                            changed = true;
                                        }
                                    }
                                });
                                ui.end_row();

                                ui.label(t.adaptive_label);
                                if ui
                                    .checkbox(&mut self.config.adaptive, t.adaptive_checkbox)
                                    .changed()
                                {
                                    self.settings.adaptive_quality = self.config.adaptive;
                                    changed = true;
                                    settings_changed = true;
                                }
                                ui.end_row();

                                ui.label(t.remote_input_label);
                                if ui
                                    .checkbox(
                                        &mut self.config.allow_remote_input,
                                        t.remote_input_checkbox,
                                    )
                                    .changed()
                                {
                                    self.settings.allow_remote_input =
                                        self.config.allow_remote_input;
                                    changed = true;
                                    settings_changed = true;
                                }
                                ui.end_row();

                                ui.label(t.audio_label);
                                if ui
                                    .checkbox(&mut self.config.audio_enabled, t.audio_checkbox)
                                    .changed()
                                {
                                    self.settings.audio_enabled = self.config.audio_enabled;
                                    changed = true;
                                    settings_changed = true;
                                }
                                ui.end_row();

                                ui.label(t.test_mode_label);
                                if ui
                                    .add_enabled(
                                        !is_running,
                                        egui::Checkbox::new(
                                            &mut self.test_pattern,
                                            t.test_mode_checkbox,
                                        ),
                                    )
                                    .changed()
                                {
                                    self.refresh_monitors();
                                }
                                ui.end_row();

                                ui.label(t.startup_label);
                                ui.vertical(|ui| {
                                    if ui
                                        .checkbox(
                                            &mut self.login_autostart,
                                            t.login_autostart_checkbox,
                                        )
                                        .changed()
                                    {
                                        if let Err(err) = set_login_autostart(self.login_autostart)
                                        {
                                            self.status_error = Some(err);
                                            self.login_autostart = is_login_autostart_enabled();
                                        }
                                    }
                                    if ui
                                        .checkbox(
                                            &mut self.settings.auto_start_broadcast,
                                            t.auto_broadcast_checkbox,
                                        )
                                        .changed()
                                    {
                                        settings_changed = true;
                                    }
                                    if self.tray.is_some()
                                        && ui
                                            .checkbox(
                                                &mut self.settings.minimize_to_tray,
                                                t.minimize_tray_checkbox,
                                            )
                                            .changed()
                                    {
                                        settings_changed = true;
                                    }
                                });
                                ui.end_row();

                                ui.label(t.language_label);
                                ui.horizontal(|ui| {
                                    for lang in Lang::ALL {
                                        if ui
                                            .selectable_value(&mut self.lang, lang, lang.label())
                                            .changed()
                                        {
                                            lang.save();
                                            if let Some(srv) = &self.server {
                                                srv.state.set_lang(lang.code());
                                            }
                                        }
                                    }
                                });
                                ui.end_row();
                            });

                        if changed {
                            self.settings.monitor = self.config.monitor;
                            self.settings.fps = self.config.fps;
                            self.settings.quality = self.config.quality;
                            self.settings.scale = self.config.scale;
                            settings_changed = true;
                            self.sync_live_config();
                        }
                        if settings_changed {
                            self.settings.save();
                        }
                    });

                    ui.add_space(10.0);

                    // --- Virtual Secondary Display Card ---
                    card_frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(t.vdisp_card_title)
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let badge_txt = if self.vdisp_status.active {
                                        t.active_badge
                                    } else {
                                        t.inactive_badge
                                    };
                                    let badge_col = if self.vdisp_status.active {
                                        Color32::from_rgb(74, 222, 128)
                                    } else {
                                        Color32::from_rgb(148, 163, 184)
                                    };
                                    ui.label(
                                        RichText::new(badge_txt)
                                            .size(11.5)
                                            .strong()
                                            .color(badge_col),
                                    );
                                },
                            );
                        });
                        ui.add_space(6.0);

                        ui.horizontal_wrapped(|ui| {
                            let (_, _, res_label) = VDISP_PRESETS[self.vdisp_res_index];
                            egui::ComboBox::from_id_salt("vdisp_res")
                                .selected_text(res_label)
                                .width(150.0)
                                .show_ui(ui, |ui| {
                                    for (idx, (_, _, label)) in VDISP_PRESETS.iter().enumerate() {
                                        ui.selectable_value(&mut self.vdisp_res_index, idx, *label);
                                    }
                                });

                            ui.selectable_value(
                                &mut self.vdisp_pos,
                                VirtualDisplayPosition::RightOfPrimary,
                                t.pos_right,
                            );
                            ui.selectable_value(
                                &mut self.vdisp_pos,
                                VirtualDisplayPosition::LeftOfPrimary,
                                t.pos_left,
                            );

                            if self.vdisp_status.active {
                                if ui.button(t.remove_vdisp).clicked() {
                                    let name = self
                                        .vdisp_status
                                        .output_name
                                        .clone()
                                        .unwrap_or_else(|| "VIRTUAL1".to_string());
                                    match remove_virtual_display(&name) {
                                        Ok(msg) => {
                                            self.vdisp_feedback = Some(msg);
                                            self.refresh_monitors();
                                        }
                                        Err(err) => self.vdisp_feedback = Some(err),
                                    }
                                }
                            } else if ui.button(t.create_vdisp).clicked() {
                                let (w, h, _) = VDISP_PRESETS[self.vdisp_res_index];
                                match create_virtual_display(w, h, self.vdisp_pos) {
                                    Ok(msg) => {
                                        self.vdisp_feedback = Some(msg);
                                        self.test_pattern = false;
                                        self.refresh_monitors();
                                        if self.monitors.len() > 1 {
                                            self.config.monitor = self.monitors.len() - 1;
                                        }
                                    }
                                    Err(err) => self.vdisp_feedback = Some(err),
                                }
                            }

                            if ui.button(t.open_display_settings).clicked() {
                                Self::open_os_display_settings();
                            }
                        });

                        ui.add_space(6.0);
                        #[cfg(target_os = "windows")]
                        let hint_text = if self.vdisp_status.active {
                            t.vdisp_windows_hint_installed
                        } else {
                            t.vdisp_windows_hint_missing
                        };
                        #[cfg(not(target_os = "windows"))]
                        let hint_text = self.vdisp_status.driver_hint.as_str();

                        ui.label(
                            RichText::new(hint_text)
                                .size(11.5)
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        if let Some(url) = self.vdisp_status.driver_url {
                            ui.hyperlink_to(
                                RichText::new(t.download_vdisp_driver)
                                    .size(11.5)
                                    .color(Color32::from_rgb(56, 189, 248)),
                                url,
                            );
                        }
                        if let Some(fb) = &self.vdisp_feedback {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(fb)
                                    .size(11.5)
                                    .color(Color32::from_rgb(253, 224, 71)),
                            );
                        }
                    });

                    ui.add_space(10.0);

                    // --- Activity Log Card ---
                    card_frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(t.activity_log_title)
                                .size(11.0)
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical()
                            .max_height(85.0)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                for line in &self.logs_cache {
                                    ui.label(
                                        RichText::new(line)
                                            .font(FontId::monospace(11.5))
                                            .color(Color32::from_rgb(203, 213, 225)),
                                    );
                                }
                            });
                    });
                });
            });
    }
}

pub fn run_gui(
    port: u16,
    config: StreamConfig,
    test_pattern: bool,
    auto_start: bool,
) -> Result<(), String> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ScreenLAN")
        .with_decorations(false)
        .with_inner_size([600.0, 780.0])
        .with_min_inner_size([520.0, 620.0]);

    if let Some((rgba, width, height)) = load_app_icon_rgba() {
        viewport = viewport.with_icon(Arc::new(egui::IconData {
            rgba,
            width,
            height,
        }));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "ScreenLAN",
        options,
        Box::new(move |cc| {
            setup_theme(&cc.egui_ctx);
            Ok(Box::new(ScreenLanApp::new(
                port,
                config,
                test_pattern,
                auto_start,
            )))
        }),
    )
    .map_err(|e| format!("GUI startup error: {e}"))
}
