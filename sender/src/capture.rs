use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    /// Tightly packed RGBA bytes (width * height * 4)
    pub rgba: Vec<u8>,
}

#[cfg(all(target_os = "linux", not(feature = "native-capture")))]
struct X11Monitor {
    name: String,
    x: i16,
    y: i16,
    width: u16,
    height: u16,
    is_primary: bool,
}

pub enum Capturer {
    #[cfg(feature = "native-capture")]
    Native {
        monitors: Vec<xcap::Monitor>,
        active_index: usize,
    },
    #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
    X11 {
        conn: x11rb::rust_connection::RustConnection,
        root: u32,
        monitors: Vec<X11Monitor>,
        active_index: usize,
    },
    TestPattern {
        width: u32,
        height: u32,
        frame_count: u64,
    },
}

impl Capturer {
    pub fn new(
        monitor_index: usize,
        test_pattern: bool,
        test_width: u32,
        test_height: u32,
    ) -> Result<Self, String> {
        if test_pattern {
            return Ok(Self::TestPattern {
                width: test_width,
                height: test_height,
                frame_count: 0,
            });
        }

        #[cfg(feature = "native-capture")]
        {
            let monitors = xcap::Monitor::all()
                .map_err(|e| format!("Impossible de lister les écrans : {e}"))?;
            if monitors.is_empty() {
                return Err(
                    "Aucun écran détecté sur ce système. Activez le mode mire de test ou créez un écran virtuel."
                        .to_string(),
                );
            }
            let active_index = monitor_index.min(monitors.len() - 1);
            return Ok(Self::Native {
                monitors,
                active_index,
            });
        }

        #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
        {
            match Self::new_x11(monitor_index) {
                Ok(x11) => return Ok(x11),
                Err(e) => {
                    eprintln!("⚠️  Capture X11 indisponible ({e}) — bascule sur la mire de test.");
                    return Ok(Self::TestPattern {
                        width: test_width,
                        height: test_height,
                        frame_count: 0,
                    });
                }
            }
        }

        #[cfg(all(not(target_os = "linux"), not(feature = "native-capture")))]
        {
            let _ = monitor_index;
            Ok(Self::TestPattern {
                width: test_width,
                height: test_height,
                frame_count: 0,
            })
        }
    }

    #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
    fn new_x11(monitor_index: usize) -> Result<Self, String> {
        use x11rb::connection::Connection;
        use x11rb::protocol::randr::ConnectionExt as RandrExt;
        use x11rb::protocol::xproto::ConnectionExt as XprotoExt;

        let (conn, screen_num) =
            x11rb::connect(None).map_err(|e| format!("Connexion X11 impossible : {e}"))?;
        let screen = &conn.setup().roots[screen_num];
        let root = screen.root;

        let mut monitors = Vec::new();
        if let Ok(cookie) = conn.randr_get_monitors(root, true) {
            if let Ok(reply) = cookie.reply() {
                for (i, m) in reply.monitors.iter().enumerate() {
                    let name = conn
                        .get_atom_name(m.name)
                        .ok()
                        .and_then(|c| c.reply().ok())
                        .and_then(|r| String::from_utf8(r.name).ok())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| format!("Écran {}", i + 1));
                    monitors.push(X11Monitor {
                        name,
                        x: m.x,
                        y: m.y,
                        width: m.width,
                        height: m.height,
                        is_primary: m.primary,
                    });
                }
            }
        }

        if monitors.is_empty() {
            monitors.push(X11Monitor {
                name: "Écran principal X11".to_string(),
                x: 0,
                y: 0,
                width: screen.width_in_pixels,
                height: screen.height_in_pixels,
                is_primary: true,
            });
        }

        let active_index = monitor_index.min(monitors.len() - 1);
        Ok(Self::X11 {
            conn,
            root,
            monitors,
            active_index,
        })
    }

    pub fn list_monitors(&self) -> Vec<MonitorInfo> {
        match self {
            #[cfg(feature = "native-capture")]
            Self::Native { monitors, .. } => monitors
                .iter()
                .enumerate()
                .map(|(index, m)| MonitorInfo {
                    index,
                    name: m.name().unwrap_or_else(|_| format!("Écran {}", index + 1)),
                    width: m.width().unwrap_or(0),
                    height: m.height().unwrap_or(0),
                    is_primary: m.is_primary().unwrap_or(index == 0),
                })
                .collect(),
            #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
            Self::X11 { monitors, .. } => monitors
                .iter()
                .enumerate()
                .map(|(index, m)| MonitorInfo {
                    index,
                    name: m.name.clone(),
                    width: m.width as u32,
                    height: m.height as u32,
                    is_primary: m.is_primary,
                })
                .collect(),
            Self::TestPattern { width, height, .. } => vec![MonitorInfo {
                index: 0,
                name: "Mire de test ScreenLAN".to_string(),
                width: *width,
                height: *height,
                is_primary: true,
            }],
        }
    }

    pub fn active_monitor(&self) -> usize {
        match self {
            #[cfg(feature = "native-capture")]
            Self::Native { active_index, .. } => *active_index,
            #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
            Self::X11 { active_index, .. } => *active_index,
            Self::TestPattern { .. } => 0,
        }
    }

    /// Returns (x, y, width, height) of the active monitor in virtual desktop coordinates.
    pub fn active_monitor_bounds(&self) -> (i32, i32, u32, u32) {
        match self {
            #[cfg(feature = "native-capture")]
            Self::Native {
                monitors,
                active_index,
            } => {
                if let Some(m) = monitors.get(*active_index) {
                    (
                        m.x().unwrap_or(0),
                        m.y().unwrap_or(0),
                        m.width().unwrap_or(1920),
                        m.height().unwrap_or(1080),
                    )
                } else {
                    (0, 0, 1920, 1080)
                }
            }
            #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
            Self::X11 {
                monitors,
                active_index,
                ..
            } => {
                if let Some(m) = monitors.get(*active_index) {
                    (m.x as i32, m.y as i32, m.width as u32, m.height as u32)
                } else {
                    (0, 0, 1920, 1080)
                }
            }
            Self::TestPattern { width, height, .. } => (0, 0, *width, *height),
        }
    }

    pub fn set_monitor(&mut self, index: usize) {
        match self {
            #[cfg(feature = "native-capture")]
            Self::Native {
                monitors,
                active_index,
            } => {
                if index < monitors.len() {
                    *active_index = index;
                }
            }
            #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
            Self::X11 {
                monitors,
                active_index,
                ..
            } => {
                if index < monitors.len() {
                    *active_index = index;
                }
            }
            Self::TestPattern { .. } => {
                let _ = index;
            }
        }
    }

    pub fn capture_frame(&mut self) -> Result<CapturedFrame, String> {
        match self {
            #[cfg(feature = "native-capture")]
            Self::Native {
                monitors,
                active_index,
            } => {
                let monitor = monitors
                    .get(*active_index)
                    .ok_or_else(|| "Index d'écran invalide".to_string())?;
                let img = monitor
                    .capture_image()
                    .map_err(|e| format!("Échec capture écran : {e}"))?;
                let (width, height) = img.dimensions();
                let mut rgba = img.into_raw();

                if let Some(cursor) = capture_cursor_info() {
                    if let (Ok(mx), Ok(my), Ok(mw), Ok(mh)) = (
                        monitor.x(),
                        monitor.y(),
                        monitor.width(),
                        monitor.height(),
                    ) {
                        let scale_x = if mw > 0 { width as f32 / mw as f32 } else { 1.0 };
                        let scale_y = if mh > 0 { height as f32 / mh as f32 } else { 1.0 };
                        let rel_x = ((cursor.x - mx) as f32 * scale_x).round() as i32;
                        let rel_y = ((cursor.y - my) as f32 * scale_y).round() as i32;
                        if rel_x >= -64
                            && rel_y >= -64
                            && rel_x < width as i32 + 64
                            && rel_y < height as i32 + 64
                        {
                            if let Some(bmp) = cursor.bitmap {
                                draw_real_cursor_bitmap(
                                    &mut rgba,
                                    width,
                                    height,
                                    rel_x - (bmp.hotspot_x as f32 * scale_x).round() as i32,
                                    rel_y - (bmp.hotspot_y as f32 * scale_y).round() as i32,
                                    &bmp,
                                );
                            } else if rel_x >= 0
                                && rel_y >= 0
                                && rel_x < width as i32
                                && rel_y < height as i32
                            {
                                let cursor_scale = monitor.scale_factor().unwrap_or(1.0).max(scale_x);
                                draw_cursor_overlay(&mut rgba, width, height, rel_x, rel_y, cursor_scale);
                            }
                        }
                    }
                }

                Ok(CapturedFrame {
                    width,
                    height,
                    rgba,
                })
            }
            #[cfg(all(target_os = "linux", not(feature = "native-capture")))]
            Self::X11 {
                conn,
                root,
                monitors,
                active_index,
            } => {
                use x11rb::protocol::xproto::{ConnectionExt as XprotoExt, ImageFormat};

                let m = monitors
                    .get(*active_index)
                    .ok_or_else(|| "Index d'écran invalide".to_string())?;
                let reply = conn
                    .get_image(
                        ImageFormat::Z_PIXMAP,
                        *root,
                        m.x,
                        m.y,
                        m.width,
                        m.height,
                        !0,
                    )
                    .map_err(|e| format!("Erreur X11 GetImage : {e}"))?
                    .reply()
                    .map_err(|e| format!("Erreur réponse X11 GetImage : {e}"))?;

                let pixel_count = (m.width as usize) * (m.height as usize);
                let mut rgba = vec![255u8; pixel_count * 4];
                // X11 ZPixmap 24/32-bit is BGRA in little-endian
                for (src, dst) in reply.data.chunks_exact(4).zip(rgba.chunks_exact_mut(4)) {
                    dst[0] = src[2]; // R
                    dst[1] = src[1]; // G
                    dst[2] = src[0]; // B
                    dst[3] = 255;    // A
                }

                if let Ok(cookie) = conn.query_pointer(*root) {
                    if let Ok(ptr) = cookie.reply() {
                        let rel_x = ptr.root_x as i32 - m.x as i32;
                        let rel_y = ptr.root_y as i32 - m.y as i32;
                        if rel_x >= 0
                            && rel_y >= 0
                            && rel_x < m.width as i32
                            && rel_y < m.height as i32
                        {
                            draw_cursor_overlay(
                                &mut rgba,
                                m.width as u32,
                                m.height as u32,
                                rel_x,
                                rel_y,
                                1.0,
                            );
                        }
                    }
                }

                Ok(CapturedFrame {
                    width: m.width as u32,
                    height: m.height as u32,
                    rgba,
                })
            }
            Self::TestPattern {
                width,
                height,
                frame_count,
            } => {
                let w = *width;
                let h = *height;
                let t = *frame_count;
                *frame_count = frame_count.wrapping_add(1);

                let mut rgba = vec![0u8; (w * h * 4) as usize];
                let bar_x = ((t * 14) % w as u64) as u32;
                let bar_w = (w / 12).max(20);

                for y in 0..h {
                    let row_offset = (y * w * 4) as usize;
                    let is_grid_y = y % 80 == 0;
                    let base_b = ((y * 255) / h.max(1)) as u8;
                    for x in 0..w {
                        let idx = row_offset + (x * 4) as usize;
                        let is_grid_x = x % 80 == 0;
                        let in_bar = x >= bar_x && x < (bar_x + bar_w);

                        if in_bar {
                            rgba[idx] = 56;
                            rgba[idx + 1] = 189;
                            rgba[idx + 2] = 248;
                            rgba[idx + 3] = 255;
                        } else if is_grid_x || is_grid_y {
                            rgba[idx] = 45;
                            rgba[idx + 1] = 55;
                            rgba[idx + 2] = 72;
                            rgba[idx + 3] = 255;
                        } else {
                            let r = ((x * 90) / w.max(1)) as u8;
                            let g = 18u8.saturating_add((base_b / 4) as u8);
                            let b = 32u8.saturating_add((base_b / 3) as u8);
                            rgba[idx] = r;
                            rgba[idx + 1] = g;
                            rgba[idx + 2] = b;
                            rgba[idx + 3] = 255;
                        }
                    }
                }

                Ok(CapturedFrame {
                    width: w,
                    height: h,
                    rgba,
                })
            }
        }
    }
}

struct CapturedCursorBitmap {
    width: u32,
    height: u32,
    hotspot_x: i32,
    hotspot_y: i32,
    /// BGRA/RGBA premultiplied or straight RGBA pixels + optional XOR invert mask
    rgba: Vec<u8>,
    xor_mask: Option<Vec<u8>>,
}

struct CursorSnapshot {
    x: i32,
    y: i32,
    bitmap: Option<CapturedCursorBitmap>,
}

fn draw_real_cursor_bitmap(
    dst: &mut [u8],
    img_w: u32,
    img_h: u32,
    origin_x: i32,
    origin_y: i32,
    bmp: &CapturedCursorBitmap,
) {
    let w_i32 = img_w as i32;
    let h_i32 = img_h as i32;
    for cy in 0..bmp.height {
        let py = origin_y + cy as i32;
        if py < 0 || py >= h_i32 {
            continue;
        }
        for cx in 0..bmp.width {
            let px = origin_x + cx as i32;
            if px < 0 || px >= w_i32 {
                continue;
            }
            let src_idx = ((cy * bmp.width + cx) * 4) as usize;
            let dst_idx = ((py as u32 * img_w + px as u32) * 4) as usize;
            if src_idx + 3 >= bmp.rgba.len() || dst_idx + 3 >= dst.len() {
                continue;
            }

            // Handle monochrome XOR invert pixels (e.g. Windows I-beam text cursor)
            if let Some(xor) = &bmp.xor_mask {
                let m_idx = (cy * bmp.width + cx) as usize;
                if m_idx < xor.len() && xor[m_idx] != 0 {
                    dst[dst_idx] = 255 - dst[dst_idx];
                    dst[dst_idx + 1] = 255 - dst[dst_idx + 1];
                    dst[dst_idx + 2] = 255 - dst[dst_idx + 2];
                    continue;
                }
            }

            let a = bmp.rgba[src_idx + 3] as u16;
            if a == 0 {
                continue;
            }
            if a == 255 {
                dst[dst_idx] = bmp.rgba[src_idx];
                dst[dst_idx + 1] = bmp.rgba[src_idx + 1];
                dst[dst_idx + 2] = bmp.rgba[src_idx + 2];
            } else {
                let inv = 255 - a;
                dst[dst_idx] = ((bmp.rgba[src_idx] as u16 * a + dst[dst_idx] as u16 * inv) / 255) as u8;
                dst[dst_idx + 1] =
                    ((bmp.rgba[src_idx + 1] as u16 * a + dst[dst_idx + 1] as u16 * inv) / 255) as u8;
                dst[dst_idx + 2] =
                    ((bmp.rgba[src_idx + 2] as u16 * a + dst[dst_idx + 2] as u16 * inv) / 255) as u8;
            }
        }
    }
}

/// Captures the real OS cursor shape + position on Windows (arrow, hand, I-beam, resize, etc.),
/// falling back to cursor position + crisp arrow if bitmap extraction fails.
#[cfg(target_os = "windows")]
fn capture_cursor_info() -> Option<CursorSnapshot> {
    use std::ffi::c_void;

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct CursorInfo {
        cb_size: u32,
        flags: u32,
        h_cursor: *mut c_void,
        pt_screen_pos: Point,
    }

    #[repr(C)]
    struct IconInfo {
        f_icon: i32,
        x_hotspot: u32,
        y_hotspot: u32,
        hbm_mask: *mut c_void,
        hbm_color: *mut c_void,
    }

    #[repr(C)]
    struct Bitmap {
        bm_type: i32,
        bm_width: i32,
        bm_height: i32,
        bm_width_bytes: i32,
        bm_planes: u16,
        bm_bits_pixel: u16,
        bm_bits: *mut c_void,
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_x_pels_per_meter: i32,
        bi_y_pels_per_meter: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    const CURSOR_SHOWING: u32 = 0x0000_0001;
    const DIB_RGB_COLORS: u32 = 0;

    #[link(name = "user32")]
    extern "system" {
        fn GetCursorInfo(pci: *mut CursorInfo) -> i32;
        fn GetIconInfo(hicon: *mut c_void, piconinfo: *mut IconInfo) -> i32;
        fn GetDC(hwnd: *mut c_void) -> *mut c_void;
        fn ReleaseDC(hwnd: *mut c_void, hdc: *mut c_void) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn GetObjectW(h: *mut c_void, c: i32, pv: *mut c_void) -> i32;
        fn GetDIBits(
            hdc: *mut c_void,
            hbm: *mut c_void,
            start: u32,
            c_lines: u32,
            lpv_bits: *mut c_void,
            lpbmi: *mut BitmapInfoHeader,
            usage: u32,
        ) -> i32;
        fn DeleteObject(ho: *mut c_void) -> i32;
    }

    let mut info = CursorInfo {
        cb_size: std::mem::size_of::<CursorInfo>() as u32,
        flags: 0,
        h_cursor: std::ptr::null_mut(),
        pt_screen_pos: Point { x: 0, y: 0 },
    };

    if unsafe { GetCursorInfo(&mut info) } == 0 || (info.flags & CURSOR_SHOWING) == 0 {
        return None;
    }

    let mut bitmap_opt = None;

    if !info.h_cursor.is_null() {
        let mut icon_info = IconInfo {
            f_icon: 0,
            x_hotspot: 0,
            y_hotspot: 0,
            hbm_mask: std::ptr::null_mut(),
            hbm_color: std::ptr::null_mut(),
        };

        if unsafe { GetIconInfo(info.h_cursor, &mut icon_info) } != 0 {
            let hdc = unsafe { GetDC(std::ptr::null_mut()) };
            if !hdc.is_null() {
                if !icon_info.hbm_color.is_null() {
                    // Color / alpha cursor (arrow, hand, resize, animated cursors)
                    let mut bm: Bitmap = unsafe { std::mem::zeroed() };
                    if unsafe {
                        GetObjectW(
                            icon_info.hbm_color,
                            std::mem::size_of::<Bitmap>() as i32,
                            &mut bm as *mut Bitmap as *mut c_void,
                        )
                    } != 0
                        && bm.bm_width > 0
                        && bm.bm_height > 0
                        && bm.bm_width <= 256
                        && bm.bm_height <= 256
                    {
                        let w = bm.bm_width as u32;
                        let h = bm.bm_height as u32;
                        let mut bi = BitmapInfoHeader {
                            bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                            bi_width: w as i32,
                            bi_height: -(h as i32), // top-down
                            bi_planes: 1,
                            bi_bit_count: 32,
                            bi_compression: 0,
                            bi_size_image: 0,
                            bi_x_pels_per_meter: 0,
                            bi_y_pels_per_meter: 0,
                            bi_clr_used: 0,
                            bi_clr_important: 0,
                        };
                        let mut bgra = vec![0u8; (w * h * 4) as usize];
                        let lines = unsafe {
                            GetDIBits(
                                hdc,
                                icon_info.hbm_color,
                                0,
                                h,
                                bgra.as_mut_ptr() as *mut c_void,
                                &mut bi,
                                DIB_RGB_COLORS,
                            )
                        };
                        if lines > 0 {
                            let mut has_alpha = false;
                            let mut rgba = vec![0u8; (w * h * 4) as usize];
                            for (src, dst) in bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4)) {
                                dst[0] = src[2];
                                dst[1] = src[1];
                                dst[2] = src[0];
                                dst[3] = src[3];
                                if src[3] != 0 {
                                    has_alpha = true;
                                }
                            }

                            // If color cursor has zero alpha channel, derive alpha from hbm_mask
                            if !has_alpha && !icon_info.hbm_mask.is_null() {
                                let mut mask_bgra = vec![0u8; (w * h * 4) as usize];
                                let mut mbi = BitmapInfoHeader {
                                    bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                                    bi_width: w as i32,
                                    bi_height: -(h as i32),
                                    bi_planes: 1,
                                    bi_bit_count: 32,
                                    bi_compression: 0,
                                    bi_size_image: 0,
                                    bi_x_pels_per_meter: 0,
                                    bi_y_pels_per_meter: 0,
                                    bi_clr_used: 0,
                                    bi_clr_important: 0,
                                };
                                let ml = unsafe {
                                    GetDIBits(
                                        hdc,
                                        icon_info.hbm_mask,
                                        0,
                                        h,
                                        mask_bgra.as_mut_ptr() as *mut c_void,
                                        &mut mbi,
                                        DIB_RGB_COLORS,
                                    )
                                };
                                if ml > 0 {
                                    for (m, dst) in
                                        mask_bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4))
                                    {
                                        // Black (0) in AND mask means opaque cursor pixel
                                        dst[3] = if m[0] == 0 { 255 } else { 0 };
                                    }
                                    has_alpha = true;
                                }
                            }

                            if has_alpha {
                                bitmap_opt = Some(CapturedCursorBitmap {
                                    width: w,
                                    height: h,
                                    hotspot_x: icon_info.x_hotspot as i32,
                                    hotspot_y: icon_info.y_hotspot as i32,
                                    rgba,
                                    xor_mask: None,
                                });
                            }
                        }
                    }
                } else if !icon_info.hbm_mask.is_null() {
                    // Monochrome cursor (e.g. I-beam text cursor: top half = AND mask, bottom half = XOR mask)
                    let mut bm: Bitmap = unsafe { std::mem::zeroed() };
                    if unsafe {
                        GetObjectW(
                            icon_info.hbm_mask,
                            std::mem::size_of::<Bitmap>() as i32,
                            &mut bm as *mut Bitmap as *mut c_void,
                        )
                    } != 0
                        && bm.bm_width > 0
                        && bm.bm_height >= 2
                        && bm.bm_width <= 256
                        && bm.bm_height <= 512
                    {
                        let w = bm.bm_width as u32;
                        let total_h = bm.bm_height as u32;
                        let h = total_h / 2;
                        let mut bi = BitmapInfoHeader {
                            bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                            bi_width: w as i32,
                            bi_height: -(total_h as i32),
                            bi_planes: 1,
                            bi_bit_count: 32,
                            bi_compression: 0,
                            bi_size_image: 0,
                            bi_x_pels_per_meter: 0,
                            bi_y_pels_per_meter: 0,
                            bi_clr_used: 0,
                            bi_clr_important: 0,
                        };
                        let mut mask_bgra = vec![0u8; (w * total_h * 4) as usize];
                        let lines = unsafe {
                            GetDIBits(
                                hdc,
                                icon_info.hbm_mask,
                                0,
                                total_h,
                                mask_bgra.as_mut_ptr() as *mut c_void,
                                &mut bi,
                                DIB_RGB_COLORS,
                            )
                        };
                        if lines > 0 {
                            let half_bytes = (w * h * 4) as usize;
                            let and_half = &mask_bgra[..half_bytes];
                            let xor_half = &mask_bgra[half_bytes..half_bytes * 2];
                            let mut rgba = vec![0u8; (w * h * 4) as usize];
                            let mut xor_mask = vec![0u8; (w * h) as usize];
                            for i in 0..(w * h) as usize {
                                let and_v = and_half[i * 4];
                                let xor_v = xor_half[i * 4];
                                if and_v == 0 && xor_v == 0 {
                                    // Black pixel
                                    rgba[i * 4..i * 4 + 4].copy_from_slice(&[0, 0, 0, 255]);
                                } else if and_v == 0 && xor_v != 0 {
                                    // White pixel
                                    rgba[i * 4..i * 4 + 4].copy_from_slice(&[255, 255, 255, 255]);
                                } else if and_v != 0 && xor_v != 0 {
                                    // Invert background pixel (I-beam!)
                                    xor_mask[i] = 1;
                                }
                            }
                            bitmap_opt = Some(CapturedCursorBitmap {
                                width: w,
                                height: h,
                                hotspot_x: icon_info.x_hotspot as i32,
                                hotspot_y: icon_info.y_hotspot as i32,
                                rgba,
                                xor_mask: Some(xor_mask),
                            });
                        }
                    }
                }
                unsafe { ReleaseDC(std::ptr::null_mut(), hdc) };
            }

            if !icon_info.hbm_color.is_null() {
                unsafe { DeleteObject(icon_info.hbm_color) };
            }
            if !icon_info.hbm_mask.is_null() {
                unsafe { DeleteObject(icon_info.hbm_mask) };
            }
        }
    }

    Some(CursorSnapshot {
        x: info.pt_screen_pos.x,
        y: info.pt_screen_pos.y,
        bitmap: bitmap_opt,
    })
}

#[cfg(not(target_os = "windows"))]
fn capture_cursor_info() -> Option<CursorSnapshot> {
    get_cursor_screen_pos().map(|(x, y)| CursorSnapshot { x, y, bitmap: None })
}

#[cfg(target_os = "linux")]
fn get_cursor_screen_pos() -> Option<(i32, i32)> {
    use std::cell::RefCell;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::ConnectionExt as XprotoExt;

    thread_local! {
        static X11_CURSOR_CONN: RefCell<Option<(x11rb::rust_connection::RustConnection, u32)>> =
            RefCell::new(None);
    }

    X11_CURSOR_CONN.with(|cell| {
        let mut guard = cell.borrow_mut();
        if guard.is_none() {
            if let Ok((conn, screen_num)) = x11rb::connect(None) {
                let root = conn.setup().roots[screen_num].root;
                *guard = Some((conn, root));
            }
        }
        if let Some((conn, root)) = guard.as_ref() {
            if let Ok(cookie) = conn.query_pointer(*root) {
                if let Ok(reply) = cookie.reply() {
                    return Some((reply.root_x as i32, reply.root_y as i32));
                }
            }
        }
        None
    })
}

#[cfg(target_os = "macos")]
fn get_cursor_screen_pos() -> Option<(i32, i32)> {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventCreate(source: *const std::ffi::c_void) -> *const std::ffi::c_void;
        fn CGEventGetLocation(event: *const std::ffi::c_void) -> CGPoint;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: *const std::ffi::c_void);
    }

    unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return None;
        }
        let pt = CGEventGetLocation(event);
        CFRelease(event);
        Some((pt.x.round() as i32, pt.y.round() as i32))
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn get_cursor_screen_pos() -> Option<(i32, i32)> {
    None
}

/// Crisp 12x19 arrow cursor mask:
/// 'B' = black outline, 'W' = white fill, '.' = transparent
const CURSOR_MASK: [&[u8]; 19] = [
    b"B...........",
    b"BB..........",
    b"BWB.........",
    b"BWWB........",
    b"BWWWB.......",
    b"BWWWWB......",
    b"BWWWWWB.....",
    b"BWWWWWWB....",
    b"BWWWWWWWB...",
    b"BWWWWWWWWB..",
    b"BWWWWWWWWWB.",
    b"BWWWWWWBBBBB",
    b"BWWWBWWB....",
    b"BWWBBWWB....",
    b"BWB..BWWB...",
    b"BB...BWWB...",
    b"B.....BWWB..",
    b"......BWWB..",
    b".......BB...",
];

fn draw_cursor_overlay(
    rgba: &mut [u8],
    img_w: u32,
    img_h: u32,
    cursor_x: i32,
    cursor_y: i32,
    scale: f32,
) {
    let pixel_scale = if scale >= 1.75 { 2 } else { 1 };
    let w_i32 = img_w as i32;
    let h_i32 = img_h as i32;

    // Subtle drop shadow pass (+1, +1)
    for (row_idx, row) in CURSOR_MASK.iter().enumerate() {
        for (col_idx, &ch) in row.iter().enumerate() {
            if ch == b'.' {
                continue;
            }
            for sy in 0..pixel_scale {
                for sx in 0..pixel_scale {
                    let px = cursor_x + (col_idx as i32) * pixel_scale + sx + pixel_scale;
                    let py = cursor_y + (row_idx as i32) * pixel_scale + sy + pixel_scale;
                    if px >= 0 && py >= 0 && px < w_i32 && py < h_i32 {
                        let idx = ((py as usize) * (img_w as usize) + (px as usize)) * 4;
                        if idx + 3 < rgba.len() {
                            // Darken existing pixel by ~35% for soft shadow
                            rgba[idx] = ((rgba[idx] as u16 * 165) / 255) as u8;
                            rgba[idx + 1] = ((rgba[idx + 1] as u16 * 165) / 255) as u8;
                            rgba[idx + 2] = ((rgba[idx + 2] as u16 * 165) / 255) as u8;
                        }
                    }
                }
            }
        }
    }

    // Crisp outline + white fill pass
    for (row_idx, row) in CURSOR_MASK.iter().enumerate() {
        for (col_idx, &ch) in row.iter().enumerate() {
            let color = match ch {
                b'B' => [12u8, 12u8, 12u8, 255u8],
                b'W' => [255u8, 255u8, 255u8, 255u8],
                _ => continue,
            };
            for sy in 0..pixel_scale {
                for sx in 0..pixel_scale {
                    let px = cursor_x + (col_idx as i32) * pixel_scale + sx;
                    let py = cursor_y + (row_idx as i32) * pixel_scale + sy;
                    if px >= 0 && py >= 0 && px < w_i32 && py < h_i32 {
                        let idx = ((py as usize) * (img_w as usize) + (px as usize)) * 4;
                        if idx + 3 < rgba.len() {
                            rgba[idx..idx + 4].copy_from_slice(&color);
                        }
                    }
                }
            }
        }
    }
}
