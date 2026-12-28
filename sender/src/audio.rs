use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use tokio::sync::broadcast;

/// Spawns a background thread that captures system audio loopback (WASAPI on Windows)
/// and broadcasts binary `"SLA1"` PCM-16 packets whenever `audio_enabled` is true and clients are connected:
/// [0..4]  b"SLA1"
/// [4..8]  u32 LE sample_rate
/// [8..10] u16 LE channels
/// [10..]  interleaved i16 LE PCM samples
pub fn spawn_audio_thread(
    audio_tx: broadcast::Sender<Arc<Vec<u8>>>,
    audio_enabled: Arc<AtomicBool>,
    active_clients: Arc<AtomicUsize>,
    stop_flag: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        while !stop_flag.load(Ordering::Relaxed) {
            if !audio_enabled.load(Ordering::Relaxed) || active_clients.load(Ordering::Relaxed) == 0 {
                std::thread::sleep(Duration::from_millis(120));
                continue;
            }

            if let Err(_e) = run_capture_session(&audio_tx, &audio_enabled, &active_clients, &stop_flag) {
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    });
}

fn run_capture_session(
    audio_tx: &broadcast::Sender<Arc<Vec<u8>>>,
    audio_enabled: &Arc<AtomicBool>,
    active_clients: &Arc<AtomicUsize>,
    stop_flag: &Arc<AtomicBool>,
) -> Result<(), String> {
    let host = cpal::default_host();

    // On Windows, WASAPI loopback is opened by calling `build_input_stream` on the default OUTPUT device.
    // On other OSes, fall back to the default input device if available.
    #[cfg(target_os = "windows")]
    let (device, supported_config) = {
        let dev = host
            .default_output_device()
            .ok_or_else(|| "No default output device".to_string())?;
        let cfg = dev
            .default_output_config()
            .map_err(|e| format!("Default output config error: {e}"))?;
        (dev, cfg)
    };

    #[cfg(target_os = "linux")]
    let (device, supported_config) = {
        // Prefer PipeWire / PulseAudio `.monitor` loopback source for system audio on Linux
        let monitor_dev = host.input_devices().ok().and_then(|mut devs| {
            devs.find(|d| {
                d.name()
                    .map(|n| {
                        let low = n.to_ascii_lowercase();
                        low.contains("monitor") || low.contains("loopback")
                    })
                    .unwrap_or(false)
            })
        });
        let dev = monitor_dev
            .or_else(|| host.default_input_device())
            .ok_or_else(|| "No audio monitor or input device".to_string())?;
        let cfg = dev
            .default_input_config()
            .map_err(|e| format!("Default input config error: {e}"))?;
        (dev, cfg)
    };

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let (device, supported_config) = {
        let dev = host
            .default_input_device()
            .ok_or_else(|| "No default audio input device".to_string())?;
        let cfg = dev
            .default_input_config()
            .map_err(|e| format!("Default input config error: {e}"))?;
        (dev, cfg)
    };

    let sample_format = supported_config.sample_format();
    let sample_rate = supported_config.sample_rate().0;
    let channels = supported_config.channels().min(2);
    let src_channels = supported_config.channels().max(1) as usize;
    let stream_config: cpal::StreamConfig = supported_config.into();

    let tx_clone = audio_tx.clone();
    let enabled_clone = Arc::clone(audio_enabled);
    let clients_clone = Arc::clone(active_clients);

    let err_fn = |_err| {};

    let stream = match sample_format {
        SampleFormat::F32 => device
            .build_input_stream(
                &stream_config,
                move |data: &[f32], _| {
                    if !enabled_clone.load(Ordering::Relaxed)
                        || clients_clone.load(Ordering::Relaxed) == 0
                        || data.is_empty()
                    {
                        return;
                    }
                    let packet = encode_pcm_f32(data, src_channels, channels, sample_rate);
                    let _ = tx_clone.send(Arc::new(packet));
                },
                err_fn,
                None,
            )
            .map_err(|e| format!("Audio stream build error: {e}"))?,
        SampleFormat::I16 => device
            .build_input_stream(
                &stream_config,
                move |data: &[i16], _| {
                    if !enabled_clone.load(Ordering::Relaxed)
                        || clients_clone.load(Ordering::Relaxed) == 0
                        || data.is_empty()
                    {
                        return;
                    }
                    let packet = encode_pcm_i16(data, src_channels, channels, sample_rate);
                    let _ = tx_clone.send(Arc::new(packet));
                },
                err_fn,
                None,
            )
            .map_err(|e| format!("Audio stream build error: {e}"))?,
        _ => return Err("Unsupported audio sample format".to_string()),
    };

    stream
        .play()
        .map_err(|e| format!("Audio stream play error: {e}"))?;

    while !stop_flag.load(Ordering::Relaxed)
        && audio_enabled.load(Ordering::Relaxed)
        && active_clients.load(Ordering::Relaxed) > 0
    {
        std::thread::sleep(Duration::from_millis(120));
    }

    drop(stream);
    Ok(())
}

fn encode_pcm_f32(samples: &[f32], src_ch: usize, dst_ch: u16, sample_rate: u32) -> Vec<u8> {
    let frames = samples.len() / src_ch;
    let mut packet = Vec::with_capacity(10 + frames * (dst_ch as usize) * 2);
    packet.extend_from_slice(b"SLA1");
    packet.extend_from_slice(&sample_rate.to_le_bytes());
    packet.extend_from_slice(&dst_ch.to_le_bytes());

    for f in 0..frames {
        let base = f * src_ch;
        for c in 0..(dst_ch as usize) {
            let s = samples[base + c.min(src_ch - 1)].clamp(-1.0, 1.0);
            let v = (s * 32767.0) as i16;
            packet.extend_from_slice(&v.to_le_bytes());
        }
    }
    packet
}

fn encode_pcm_i16(samples: &[i16], src_ch: usize, dst_ch: u16, sample_rate: u32) -> Vec<u8> {
    let frames = samples.len() / src_ch;
    let mut packet = Vec::with_capacity(10 + frames * (dst_ch as usize) * 2);
    packet.extend_from_slice(b"SLA1");
    packet.extend_from_slice(&sample_rate.to_le_bytes());
    packet.extend_from_slice(&dst_ch.to_le_bytes());

    for f in 0..frames {
        let base = f * src_ch;
        for c in 0..(dst_ch as usize) {
            let v = samples[base + c.min(src_ch - 1)];
            packet.extend_from_slice(&v.to_le_bytes());
        }
    }
    packet
}
