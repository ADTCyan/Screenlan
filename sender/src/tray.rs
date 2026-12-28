#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ShowWindow,
    ToggleBroadcast,
    Quit,
}

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// Decodes the embedded `assets/icon.png` into `(rgba_bytes, width, height)`.
pub fn load_app_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let decoder = png::Decoder::new(std::io::Cursor::new(APP_ICON_PNG));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];

    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for c in bytes.chunks_exact(3) {
                out.extend_from_slice(&[c[0], c[1], c[2], 255]);
            }
            out
        }
        _ => return None,
    };

    Some((rgba, info.width, info.height))
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
mod platform {
    use super::{load_app_icon_rgba, TrayAction};
    use crate::i18n::Strings;
    use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

    pub struct TrayController {
        _tray: TrayIcon,
        show_id: MenuId,
        toggle_id: MenuId,
        quit_id: MenuId,
    }

    impl TrayController {
        pub fn new(t: &Strings) -> Option<Self> {
            let menu = Menu::new();
            let show_item = MenuItem::new(t.tray_show, true, None);
            let toggle_item = MenuItem::new(t.tray_toggle, true, None);
            let quit_item = MenuItem::new(t.tray_quit, true, None);

            let show_id = show_item.id().clone();
            let toggle_id = toggle_item.id().clone();
            let quit_id = quit_item.id().clone();

            let _ = menu.append(&show_item);
            let _ = menu.append(&toggle_item);
            let _ = menu.append(&quit_item);

            let (rgba, w, h) = load_app_icon_rgba()?;
            let icon = Icon::from_rgba(rgba, w, h).ok()?;
            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("ScreenLAN")
                .with_icon(icon)
                .build()
                .ok()?;

            Some(Self {
                _tray: tray,
                show_id,
                toggle_id,
                quit_id,
            })
        }

        pub fn poll_action(&self) -> Option<TrayAction> {
            if let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == self.show_id {
                    return Some(TrayAction::ShowWindow);
                } else if event.id == self.toggle_id {
                    return Some(TrayAction::ToggleBroadcast);
                } else if event.id == self.quit_id {
                    return Some(TrayAction::Quit);
                }
            }
            if let Ok(event) = TrayIconEvent::receiver().try_recv() {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    return Some(TrayAction::ShowWindow);
                }
            }
            None
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod platform {
    use super::TrayAction;
    use crate::i18n::Strings;

    pub struct TrayController;

    impl TrayController {
        pub fn new(_t: &Strings) -> Option<Self> {
            None
        }

        pub fn poll_action(&self) -> Option<TrayAction> {
            None
        }
    }
}

pub use platform::TrayController;
