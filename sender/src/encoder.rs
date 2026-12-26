use jpeg_encoder::{ColorType, Encoder};

/// Encodes an RGBA frame into a binary WebSocket packet:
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
        .map_err(|e| format!("Erreur encodage JPEG : {e}"))?;

    Ok(packet)
}

/// Fast nearest-neighbor / box-friendly RGBA -> RGB downscaler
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
