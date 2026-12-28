use jpeg_encoder::{ColorType, Encoder};

/// Dirty-region comparison result between two consecutive RGBA frames.
pub enum FrameDiff {
    /// Identical pixels — skip encoding & network transmission completely.
    Unchanged,
    /// Only a sub-rectangle changed (< 45% of screen area) — send a delta JPEG tile.
    DirtyRect { x: u32, y: u32, w: u32, h: u32 },
    /// Large portion changed (or resolution changed) — send a full JPEG frame.
    FullFrame,
}

/// Fast bounding-box diff between `prev` and `curr` RGBA frames (using 32-pixel block scanning).
pub fn compute_frame_diff(prev: &[u8], curr: &[u8], width: u32, height: u32) -> FrameDiff {
    if prev.len() != curr.len() || width == 0 || height == 0 {
        return FrameDiff::FullFrame;
    }

    let w = width as usize;
    let h = height as usize;
    let row_bytes = w * 4;
    const BLOCK: usize = 32;

    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    let mut any_diff = false;

    let mut by = 0;
    while by < h {
        let y_end = (by + BLOCK).min(h);
        let mut bx = 0;
        while bx < w {
            let x_end = (bx + BLOCK).min(w);
            let mut block_changed = false;

            // Compare rows in this block (step by 2 rows for speed, exact byte slices)
            let mut y = by;
            while y < y_end {
                let start = y * row_bytes + bx * 4;
                let end = y * row_bytes + x_end * 4;
                if prev[start..end] != curr[start..end] {
                    block_changed = true;
                    break;
                }
                y += 1;
            }

            if block_changed {
                any_diff = true;
                if bx < min_x {
                    min_x = bx;
                }
                if by < min_y {
                    min_y = by;
                }
                if x_end > max_x {
                    max_x = x_end;
                }
                if y_end > max_y {
                    max_y = y_end;
                }
            }

            bx += BLOCK;
        }
        by += BLOCK;
    }

    if !any_diff {
        return FrameDiff::Unchanged;
    }

    let rect_w = (max_x - min_x) as u32;
    let rect_h = (max_y - min_y) as u32;
    let rect_area = (rect_w as u64) * (rect_h as u64);
    let full_area = (width as u64) * (height as u64);

    if rect_area * 100 < full_area * 45 {
        FrameDiff::DirtyRect {
            x: min_x as u32,
            y: min_y as u32,
            w: rect_w,
            h: rect_h,
        }
    } else {
        FrameDiff::FullFrame
    }
}

/// Encodes a full RGBA frame into a binary WebSocket packet:
/// [0..4]   u32 LE width
/// [4..8]   u32 LE height
/// [8..12]  u32 LE sequence number
/// [12..]   JPEG payload
pub fn encode_frame_packet(
    rgba: &[u8],
    width: u32,
    height: u32,
    scale: f32,
    quality: u8,
    seq: u32,
) -> Result<Vec<u8>, String> {
    let clamped_scale = scale.clamp(0.25, 1.0);
    let clamped_quality = quality.clamp(20, 98);

    let (target_w, target_h, rgb_buf) = if (clamped_scale - 1.0).abs() < 0.01 {
        let mut rgb = Vec::with_capacity((width * height * 3) as usize);
        for chunk in rgba.chunks_exact(4) {
            rgb.push(chunk[0]);
            rgb.push(chunk[1]);
            rgb.push(chunk[2]);
        }
        (width, height, rgb)
    } else {
        let tw = ((width as f32 * clamped_scale).round() as u32).max(16);
        let th = ((height as f32 * clamped_scale).round() as u32).max(16);
        let rgb = downscale_rgba_to_rgb(rgba, width, height, tw, th);
        (tw, th, rgb)
    };

    let mut packet = Vec::with_capacity(12 + (target_w * target_h / 6) as usize);
    packet.extend_from_slice(&target_w.to_le_bytes());
    packet.extend_from_slice(&target_h.to_le_bytes());
    packet.extend_from_slice(&seq.to_le_bytes());

    let encoder = Encoder::new(&mut packet, clamped_quality);
    encoder
        .encode(&rgb_buf, target_w as u16, target_h as u16, ColorType::Rgb)
        .map_err(|e| format!("JPEG encode error: {e}"))?;

    Ok(packet)
}

/// Encodes only a changed rectangular region ("SLT1" delta tile packet):
/// [0..4]   magic b"SLT1"
/// [4..8]   u32 LE full canvas width (scaled)
/// [8..12]  u32 LE full canvas height (scaled)
/// [12..16] u32 LE tile X (scaled)
/// [16..20] u32 LE tile Y (scaled)
/// [20..24] u32 LE tile width (scaled)
/// [24..28] u32 LE tile height (scaled)
/// [28..]   JPEG payload for the tile
#[allow(clippy::too_many_arguments)]
pub fn encode_tile_packet(
    rgba: &[u8],
    src_w: u32,
    src_h: u32,
    rect_x: u32,
    rect_y: u32,
    rect_w: u32,
    rect_h: u32,
    scale: f32,
    quality: u8,
) -> Result<Vec<u8>, String> {
    let clamped_scale = scale.clamp(0.25, 1.0);
    let clamped_quality = quality.clamp(20, 98);

    let full_w = if (clamped_scale - 1.0).abs() < 0.01 {
        src_w
    } else {
        ((src_w as f32 * clamped_scale).round() as u32).max(16)
    };
    let full_h = if (clamped_scale - 1.0).abs() < 0.01 {
        src_h
    } else {
        ((src_h as f32 * clamped_scale).round() as u32).max(16)
    };

    let dst_x = ((rect_x as f32 * full_w as f32) / src_w as f32).floor() as u32;
    let dst_y = ((rect_y as f32 * full_h as f32) / src_h as f32).floor() as u32;
    let dst_x2 = (((rect_x + rect_w) as f32 * full_w as f32) / src_w as f32)
        .ceil()
        .min(full_w as f32) as u32;
    let dst_y2 = (((rect_y + rect_h) as f32 * full_h as f32) / src_h as f32)
        .ceil()
        .min(full_h as f32) as u32;
    let tile_w = dst_x2.saturating_sub(dst_x).max(8).min(full_w - dst_x);
    let tile_h = dst_y2.saturating_sub(dst_y).max(8).min(full_h - dst_y);

    let mut rgb = Vec::with_capacity((tile_w * tile_h * 3) as usize);
    let src_w_usize = src_w as usize;

    if full_w == src_w && full_h == src_h {
        for y in dst_y..(dst_y + tile_h) {
            let row = (y as usize) * src_w_usize;
            for x in dst_x..(dst_x + tile_w) {
                let idx = (row + x as usize) * 4;
                rgb.push(rgba[idx]);
                rgb.push(rgba[idx + 1]);
                rgb.push(rgba[idx + 2]);
            }
        }
    } else {
        for dy in dst_y..(dst_y + tile_h) {
            let sy = ((dy as u64 * src_h as u64) / full_h as u64).min(src_h as u64 - 1) as usize;
            let row = sy * src_w_usize;
            for dx in dst_x..(dst_x + tile_w) {
                let sx =
                    ((dx as u64 * src_w as u64) / full_w as u64).min(src_w as u64 - 1) as usize;
                let idx = (row + sx) * 4;
                rgb.push(rgba[idx]);
                rgb.push(rgba[idx + 1]);
                rgb.push(rgba[idx + 2]);
            }
        }
    }

    let mut packet = Vec::with_capacity(28 + (tile_w * tile_h / 5) as usize);
    packet.extend_from_slice(b"SLT1");
    packet.extend_from_slice(&full_w.to_le_bytes());
    packet.extend_from_slice(&full_h.to_le_bytes());
    packet.extend_from_slice(&dst_x.to_le_bytes());
    packet.extend_from_slice(&dst_y.to_le_bytes());
    packet.extend_from_slice(&tile_w.to_le_bytes());
    packet.extend_from_slice(&tile_h.to_le_bytes());

    let encoder = Encoder::new(&mut packet, clamped_quality);
    encoder
        .encode(&rgb, tile_w as u16, tile_h as u16, ColorType::Rgb)
        .map_err(|e| format!("JPEG tile encode error: {e}"))?;

    Ok(packet)
}

/// Fast nearest-neighbor RGBA -> RGB downscaler
fn downscale_rgba_to_rgb(
    src: &[u8],
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
) -> Vec<u8> {
    let mut dst = Vec::with_capacity((dst_w * dst_h * 3) as usize);
    let src_w_usize = src_w as usize;

    for dy in 0..dst_h {
        let sy = ((dy as u64 * src_h as u64) / dst_h as u64) as usize;
        let row_start = sy * src_w_usize;
        for dx in 0..dst_w {
            let sx = ((dx as u64 * src_w as u64) / dst_w as u64) as usize;
            let idx = (row_start + sx) * 4;
            dst.push(src[idx]);
            dst.push(src[idx + 1]);
            dst.push(src[idx + 2]);
        }
    }

    dst
}
