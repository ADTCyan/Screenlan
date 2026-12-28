#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ShowWindow,
    ToggleBroadcast,
    Quit,
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
mod platform {
    use super::TrayAction;
    use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

    pub struct TrayController {
        _tray: TrayIcon,
        show_id: MenuId,
        toggle_id: MenuId,
        quit_id: MenuId,
    }

    impl TrayController {
        pub fn new() -> Option<Self> {
            let menu = Menu::new();
            let show_item = MenuItem::new("Show ScreenLAN", true, None);
            let toggle_item = MenuItem::new("Start / Stop Broadcast", true, None);
            let quit_item = MenuItem::new("Quit", true, None);

            let show_id = show_item.id().clone();
            let toggle_id = toggle_item.id().clone();
            let quit_id = quit_item.id().clone();

            let _ = menu.append(&show_item);
            let _ = menu.append(&toggle_item);
            let _ = menu.append(&quit_item);

            let icon = build_tray_icon()?;
            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("ScreenLAN — Secondary Display")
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

    fn build_tray_icon() -> Option<Icon> {
        let size = 32usize;
        let mut rgba = vec![0u8; size * size * 4];
        for y in 0..size {
            for x in 0..size {
                let idx = (y * size + x) * 4;
                let border = x < 2 || y < 2 || x >= size - 2 || y >= size - 2;
                let inner_screen = x >= 5 && x < size - 5 && y >= 6 && y < size - 9;
                let stand = (x >= 13 && x < 19 && y >= size - 9 && y < size - 5)
                    || (x >= 9 && x < 23 && y >= size - 5 && y < size - 3);
                if border {
                    rgba[idx..idx + 4].copy_from_slice(&[14, 165, 233, 255]);
                } else if inner_screen {
                    rgba[idx..idx + 4].copy_from_slice(&[56, 189, 248, 255]);
                } else if stand {
                    rgba[idx..idx + 4].copy_from_slice(&[226, 232, 240, 255]);
                } else {
                    rgba[idx..idx + 4].copy_from_slice(&[15, 23, 42, 255]);
                }
            }
        }
        Icon::from_rgba(rgba, size as u32, size as u32).ok()
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod platform {
    use super::TrayAction;

    pub struct TrayController;

    impl TrayController {
        pub fn new() -> Option<Self> {
            None
        }

        pub fn poll_action(&self) -> Option<TrayAction> {
            None
        }
    }
}

pub use platform::TrayController;
