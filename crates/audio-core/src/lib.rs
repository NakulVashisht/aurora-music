pub mod bands;
pub mod beat_detector;
pub mod capture;
pub mod config;
pub mod envelopes;
pub mod fft_processor;
pub mod frame;
pub mod pipeline;
pub mod ring_buffer;

pub use frame::AudioFrame;
pub use ringbuf::HeapProd;

/// What a capture backend reports once its stream is live.
pub struct CaptureInfo {
    pub sample_rate: u32,
    pub channels: u16,
}

/// Platform-agnostic system audio capture.
///
/// Note: deliberately not `Send` — backends such as WASAPI hold non-Send OS handles.
/// `pipeline::run_pipeline` constructs and runs the capture on a single dedicated thread.
pub trait SystemAudioCapture: 'static {
    /// Start capturing mono f32 samples into `tx` and report the stream format.
    fn start(&mut self, tx: HeapProd<f32>) -> anyhow::Result<CaptureInfo>;
    fn stop(&mut self);
}
