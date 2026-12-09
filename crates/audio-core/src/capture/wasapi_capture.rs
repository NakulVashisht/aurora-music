use cpal::traits::{DeviceTrait, HostTrait};
use ringbuf::HeapProd;

use crate::capture::cpal_common;
use crate::{CaptureInfo, SystemAudioCapture};

/// WASAPI loopback capture.
/// cpal 0.15 transparently enables loopback mode when an *output* device is opened as an
/// input stream (see cpal::host::WASAPI docs), which is exactly system-audio capture.
pub struct WasapiLoopback {
    stream: Option<cpal::Stream>,
}

impl WasapiLoopback {
    pub fn new() -> Self {
        Self { stream: None }
    }
}

impl Default for WasapiLoopback {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemAudioCapture for WasapiLoopback {
    fn start(&mut self, tx: HeapProd<f32>) -> anyhow::Result<CaptureInfo> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| anyhow::anyhow!("no default output device for WASAPI loopback"))?;
        tracing::info!(device = %device.name()?, "starting WASAPI loopback capture");
        let (stream, info) = cpal_common::open_stream(&device, tx)?;
        self.stream = Some(stream);
        Ok(info)
    }

    fn stop(&mut self) {
        // Dropping the cpal Stream halts the callback.
        self.stream = None;
    }
}
