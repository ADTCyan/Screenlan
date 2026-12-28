use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum RemoteInputEvent {
    Move { x: f32, y: f32 },
    Down { x: f32, y: f32, button: u8 },
    Up { x: f32, y: f32, button: u8 },
    Wheel { #[allow(dead_code)] dx: f32, dy: f32 },
    Key { key: String, down: bool },
}

/// Injects a remote pointer/touch/wheel/keyboard event mapped to `monitor_bounds` `(mx, my, mw, mh)`.
pub fn handle_remote_input(event: RemoteInputEvent, monitor_bounds: (i32, i32, u32, u32)) {
    let (mx, my, mw, mh) = monitor_bounds;
    match event {
        RemoteInputEvent::Move { x, y } => {
            let (sx, sy) = map_normalized(x, y, mx, my, mw, mh);
            platform::mouse_move(sx, sy);
        }
        RemoteInputEvent::Down { x, y, button } => {
            let (sx, sy) = map_normalized(x, y, mx, my, mw, mh);
            platform::mouse_move(sx, sy);
            platform::mouse_button(button, true);
        }
        RemoteInputEvent::Up { x, y, button } => {
            let (sx, sy) = map_normalized(x, y, mx, my, mw, mh);
            platform::mouse_move(sx, sy);
            platform::mouse_button(button, false);
        }
        RemoteInputEvent::Wheel { dx: _, dy } => {
            platform::mouse_wheel(dy);
        }
        RemoteInputEvent::Key { key, down } => {
            platform::key_event(&key, down);
        }
    }
}

fn map_normalized(nx: f32, ny: f32, mx: i32, my: i32, mw: u32, mh: u32) -> (i32, i32) {
    let cx = nx.clamp(0.0, 1.0);
    let cy = ny.clamp(0.0, 1.0);
    let sx = mx + (cx * (mw.saturating_sub(1)) as f32).round() as i32;
    let sy = my + (cy * (mh.saturating_sub(1)) as f32).round() as i32;
    (sx, sy)
}

#[cfg(target_os = "windows")]
mod platform {
    use std::mem::size_of;

    const INPUT_MOUSE: u32 = 0;
    const INPUT_KEYBOARD: u32 = 1;

    const MOUSEEVENTF_MOVE: u32 = 0x0001;
    const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
    const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
    const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
    const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
    const MOUSEEVENTF_MIDDLEDOWN: u32 = 0x0020;
    const MOUSEEVENTF_MIDDLEUP: u32 = 0x0040;
    const MOUSEEVENTF_WHEEL: u32 = 0x0800;
    const MOUSEEVENTF_VIRTUALDESK: u32 = 0x4000;
    const MOUSEEVENTF_ABSOLUTE: u32 = 0x8000;

    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const KEYEVENTF_UNICODE: u32 = 0x0004;

    const SM_XVIRTUALSCREEN: i32 = 76;
    const SM_YVIRTUALSCREEN: i32 = 77;
    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_CYVIRTUALSCREEN: i32 = 79;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MouseInput {
        dx: i32,
        dy: i32,
        mouse_data: u32,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        w_vk: u16,
        w_scan: u16,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    union InputUnion {
        mi: MouseInput,
        ki: KeybdInput,
        _pad: [u64; 4],
    }

    #[repr(C)]
    struct Input {
        r#type: u32,
        u: InputUnion,
    }

    #[link(name = "user32")]
    extern "system" {
        fn SendInput(c_inputs: u32, p_inputs: *const Input, cb_size: i32) -> u32;
        fn GetSystemMetrics(n_index: i32) -> i32;
    }

    fn send_one(input: Input) {
        unsafe {
            SendInput(1, &input, size_of::<Input>() as i32);
        }
    }

    pub fn mouse_move(x: i32, y: i32) {
        let vx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        let vy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
        let vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) }.max(1);
        let vh = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) }.max(1);

        let abs_x = (((x - vx) as f64 * 65535.0) / (vw - 1).max(1) as f64).round() as i32;
        let abs_y = (((y - vy) as f64 * 65535.0) / (vh - 1).max(1) as f64).round() as i32;

        send_one(Input {
            r#type: INPUT_MOUSE,
            u: InputUnion {
                mi: MouseInput {
                    dx: abs_x,
                    dy: abs_y,
                    mouse_data: 0,
                    dw_flags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        });
    }

    pub fn mouse_button(button: u8, down: bool) {
        let flags = match (button, down) {
            (0, true) => MOUSEEVENTF_LEFTDOWN,
            (0, false) => MOUSEEVENTF_LEFTUP,
            (1, true) => MOUSEEVENTF_MIDDLEDOWN,
            (1, false) => MOUSEEVENTF_MIDDLEUP,
            (2, true) => MOUSEEVENTF_RIGHTDOWN,
            (2, false) => MOUSEEVENTF_RIGHTUP,
            _ => return,
        };
        send_one(Input {
            r#type: INPUT_MOUSE,
            u: InputUnion {
                mi: MouseInput {
                    dx: 0,
                    dy: 0,
                    mouse_data: 0,
                    dw_flags: flags,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        });
    }

    pub fn mouse_wheel(dy: f32) {
        // Browser deltaY > 0 means scroll down, Win32 negative wheel delta means scroll down
        let delta = (-dy.clamp(-10.0, 10.0) * 120.0).round() as i32;
        send_one(Input {
            r#type: INPUT_MOUSE,
            u: InputUnion {
                mi: MouseInput {
                    dx: 0,
                    dy: 0,
                    mouse_data: delta as u32,
                    dw_flags: MOUSEEVENTF_WHEEL,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        });
    }

    fn map_special_vk(key: &str) -> Option<u16> {
        match key {
            "Backspace" => Some(0x08),
            "Tab" => Some(0x09),
            "Enter" => Some(0x0D),
            "Shift" => Some(0x10),
            "Control" => Some(0x11),
            "Alt" => Some(0x12),
            "Escape" => Some(0x1B),
            " " | "Space" => Some(0x20),
            "PageUp" => Some(0x21),
            "PageDown" => Some(0x22),
            "End" => Some(0x23),
            "Home" => Some(0x24),
            "ArrowLeft" => Some(0x25),
            "ArrowUp" => Some(0x26),
            "ArrowRight" => Some(0x27),
            "ArrowDown" => Some(0x28),
            "Delete" => Some(0x2E),
            "Meta" => Some(0x5B),
            _ => None,
        }
    }

    pub fn key_event(key: &str, down: bool) {
        if let Some(vk) = map_special_vk(key) {
            let flags = if down { 0 } else { KEYEVENTF_KEYUP };
            send_one(Input {
                r#type: INPUT_KEYBOARD,
                u: InputUnion {
                    ki: KeybdInput {
                        w_vk: vk,
                        w_scan: 0,
                        dw_flags: flags,
                        time: 0,
                        dw_extra_info: 0,
                    },
                },
            });
            return;
        }

        // Printable Unicode character
        let mut chars = key.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            let mut buf = [0u16; 2];
            let encoded = ch.encode_utf16(&mut buf);
            let flags = if down {
                KEYEVENTF_UNICODE
            } else {
                KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
            };
            for &unit in encoded.iter() {
                send_one(Input {
                    r#type: INPUT_KEYBOARD,
                    u: InputUnion {
                        ki: KeybdInput {
                            w_vk: 0,
                            w_scan: unit,
                            dw_flags: flags,
                            time: 0,
                            dw_extra_info: 0,
                        },
                    },
                });
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::cell::RefCell;
    use x11rb::connection::Connection;
    use x11rb::protocol::xtest::ConnectionExt as XTestExt;

    thread_local! {
        static X11_INPUT_CONN: RefCell<Option<(x11rb::rust_connection::RustConnection, u32)>> =
            RefCell::new(None);
    }

    fn with_x11<F: FnOnce(&x11rb::rust_connection::RustConnection, u32)>(f: F) {
        X11_INPUT_CONN.with(|cell| {
            let mut guard = cell.borrow_mut();
            if guard.is_none() {
                if let Ok((conn, screen)) = x11rb::connect(None) {
                    let root = conn.setup().roots[screen].root;
                    *guard = Some((conn, root));
                }
            }
            if let Some((conn, root)) = guard.as_ref() {
                f(conn, *root);
                let _ = conn.flush();
            }
        });
    }

    pub fn mouse_move(x: i32, y: i32) {
        with_x11(|conn, root| {
            let _ = conn.xtest_fake_input(6, 0, 0, root, x as i16, y as i16, 0);
        });
    }

    pub fn mouse_button(button: u8, down: bool) {
        let x11_btn = match button {
            0 => 1,
            1 => 2,
            2 => 3,
            _ => return,
        };
        let ev_type = if down { 4 } else { 5 }; // ButtonPress / ButtonRelease
        with_x11(|conn, root| {
            let _ = conn.xtest_fake_input(ev_type, x11_btn, 0, root, 0, 0, 0);
        });
    }

    pub fn mouse_wheel(dy: f32) {
        let btn = if dy > 0.0 { 5 } else { 4 };
        with_x11(|conn, root| {
            let _ = conn.xtest_fake_input(4, btn, 0, root, 0, 0, 0);
            let _ = conn.xtest_fake_input(5, btn, 0, root, 0, 0, 0);
        });
    }

    pub fn key_event(_key: &str, _down: bool) {}
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventCreateMouseEvent(
            source: *const c_void,
            mouse_type: u32,
            mouse_cursor_position: CGPoint,
            mouse_button: u32,
        ) -> *const c_void;
        fn CGEventPost(tap: u32, event: *const c_void);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: *const c_void);
    }

    static LAST_POS: std::sync::Mutex<(f64, f64)> = std::sync::Mutex::new((0.0, 0.0));

    pub fn mouse_move(x: i32, y: i32) {
        let pt = CGPoint {
            x: x as f64,
            y: y as f64,
        };
        if let Ok(mut p) = LAST_POS.lock() {
            *p = (pt.x, pt.y);
        }
        unsafe {
            let ev = CGEventCreateMouseEvent(std::ptr::null(), 5, pt, 0); // kCGEventMouseMoved
            if !ev.is_null() {
                CGEventPost(0, ev);
                CFRelease(ev);
            }
        }
    }

    pub fn mouse_button(button: u8, down: bool) {
        let (x, y) = LAST_POS.lock().map(|p| *p).unwrap_or((0.0, 0.0));
        let pt = CGPoint { x, y };
        let (ev_type, cg_btn) = match (button, down) {
            (0, true) => (1, 0),  // LeftMouseDown
            (0, false) => (2, 0), // LeftMouseUp
            (2, true) => (3, 1),  // RightMouseDown
            (2, false) => (4, 1), // RightMouseUp
            _ => return,
        };
        unsafe {
            let ev = CGEventCreateMouseEvent(std::ptr::null(), ev_type, pt, cg_btn);
            if !ev.is_null() {
                CGEventPost(0, ev);
                CFRelease(ev);
            }
        }
    }

    pub fn mouse_wheel(_dy: f32) {}
    pub fn key_event(_key: &str, _down: bool) {}
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
mod platform {
    pub fn mouse_move(_x: i32, _y: i32) {}
    pub fn mouse_button(_button: u8, _down: bool) {}
    pub fn mouse_wheel(_dy: f32) {}
    pub fn key_event(_key: &str, _down: bool) {}
}
