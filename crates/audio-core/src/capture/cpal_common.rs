use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{Data, Device, SampleFormat, Stream, StreamConfig, SupportedStreamConfigRange};
use ringbuf::traits::Producer;
use ringbuf::HeapProd;

use crate::CaptureInfo;

/// Pick a capture format: prefer the endpoint's input configs; for a WASAPI render
/// endpoint (loopback) fall back to its output mix config.
/// F32 first (the OS mix format), then I16, then U16 — exotic formats like U8 are avoided.
pub fn pick_format(device: &Device) -> anyhow::Result<(StreamConfig, SampleFormat)> {
    let mut ranges: Vec<SupportedStreamConfigRange> = Vec::new();
    if let Ok(it) = device.supported_input_configs() {
        ranges.extend(it);
    }
    if let Ok(it) = device.supported_output_configs() {
        ranges.extend(it);
    }

    for want in [SampleFormat::F32, SampleFormat::I16, SampleFormat::U16] {
        if let Some(c) = ranges
            .iter()
            .filter(|c| c.sample_format() == want)
            .max_by(|a, b| a.max_sample_rate().cmp(&b.max_sample_rate()))
        {
            // Clone: SupportedStreamConfigRange is consumed by with_max_sample_rate.
            let c = c.clone();
            return Ok((c.with_max_sample_rate().config(), want));
        }
    }

    anyhow::bail!(
        "device '{}' exposes no supported capture format",
        device.name().unwrap_or_else(|_| "unknown".to_string())
    )
}

/// Open, start and return a mono-f32 input stream; samples land in `tx`.
pub fn open_stream(device: &Device, tx: HeapProd<f32>) -> anyhow::Result<(Stream, CaptureInfo)> {
    let (config, format) = pick_format(device)?;
    let channels = config.channels.max(1);
    let mut tx = tx;
    let stream = device.build_input_stream_raw(
        &config,
        format,
        move |data: &Data, _| match format {
            SampleFormat::F32 => {
                if let Some(s) = data.as_slice::<f32>() {
                    downmix(s, channels, |v| v, &mut tx);
                }
            }
            SampleFormat::I16 => {
                if let Some(s) = data.as_slice::<i16>() {
                    downmix(s, channels, |v| v as f32 / 32768.0, &mut tx);
                }
            }
            SampleFormat::U16 => {
                if let Some(s) = data.as_slice::<u16>() {
                    downmix(s, channels, |v| (v as f32 - 32768.0) / 32768.0, &mut tx);
                }
            }
            _ => {}
        },
        |e| tracing::error!(error = %e, "capture stream error"),
        None,
    )?;
    stream.play()?;
    Ok((
        stream,
        CaptureInfo {
            sample_rate: config.sample_rate.0,
            channels,
        },
    ))
}

/// Interleaved multi-channel -> mono.
/// shortcut: overflow silently drops the newest samples; fine because the DSP thread
/// drains an 8192-sample ring 60 times per second.
fn downmix<T: Copy>(data: &[T], channels: u16, conv: impl Fn(T) -> f32, tx: &mut HeapProd<f32>) {
    let ch = channels as usize;
    let mut i = 0;
    while i + ch <= data.len() {
        let mut acc = 0.0f32;
        for c in 0..ch {
            acc += conv(data[i + c]);
        }
        let _ = tx.try_push(acc / ch as f32);
        i += ch;
    }
}