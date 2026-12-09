use ringbuf::HeapProd;

use crate::{CaptureInfo, SystemAudioCapture};

/// macOS system-audio capture — NOT IMPLEMENTED.
///
/// CoreAudio has no built-in output loopback. The viable routes are:
/// 1. ScreenCaptureKit (macOS 12.3+) audio capture via the `objc2` bindings (heavy dep,
///    only worth adding once a Mac is available to calibrate it), or
/// 2. a virtual device such as BlackHole/Loopback installed by the user, which cpal can
///    then read as a normal input device.
/// Until then this returns an explicit error so the UI can degrade gracefully.
pub struct CoreAudioCapture {
    _started: bool,
}

impl CoreAudioCapture {
    pub fn new() -> Self {
        Self { _started: false }
    }
}

impl Default for CoreAudioCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemAudioCapture for CoreAudioCapture {
    fn start(&mut self, _tx: HeapProd<f32>) -> anyhow::Result<CaptureInfo> {
        Err(anyhow::anyhow!(
            "macOS system-audio capture requires ScreenCaptureKit (objc2) or a BlackHole \
             virtual device — see crates/audio-core/src/capture/coreaudio_capture.rs"
        ))
    }

    fn stop(&mut self) {
        self._started = false;
    }
}
