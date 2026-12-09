use cpal::traits::{DeviceTrait, HostTrait};
use ringbuf::HeapProd;

use crate::capture::cpal_common;
use crate::{CaptureInfo, SystemAudioCapture};

/// Linux system-audio capture via cpal/ALSA.
///
/// Strategy: pick a *monitor/loopback* source:
/// - PipeWire and PulseAudio expose monitor sources whose names contain "monitor".
/// - Plain ALSA needs the `snd-aloop` kernel module; its device name contains "Loopback".
/// If none is found the command errors with an actionable message instead of silently
/// capturing a microphone.
pub struct PipeWireCapture {
    stream: Option<cpal::Stream>,
}

impl PipeWireCapture {
    pub fn new() -> Self {
        Self { stream: None }
    }
}

impl Default for PipeWireCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemAudioCapture for PipeWireCapture {
    fn start(&mut self, tx: HeapProd<f32>) -> anyhow::Result<CaptureInfo> {
        let host = cpal::default_host();
        let device = host
            .input_devices()?
            .find(|d| {
                d.name()
                    .map(|n| {
                        let n = n.to_lowercase();
                        n.contains("monitor") || n.contains("loopback")
                    })
                    .unwrap_or(false)
            })
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "no monitor/loopback ALSA source found; on plain ALSA load snd-aloop \
                     (modprobe snd-aloop) or run under PipeWire/PulseAudio"
                )
            })?;
        tracing::info!(device = %device.name()?, "starting Linux monitor capture");
        let (stream, info) = cpal_common::open_stream(&device, tx)?;
        self.stream = Some(stream);
        Ok(info)
    }

    fn stop(&mut self) {
        self.stream = None;
    }
}
