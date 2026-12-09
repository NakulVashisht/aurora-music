use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::bands::BandExtractor;
use crate::beat_detector::BeatDetector;
use crate::config::*;
use crate::envelopes::EnvelopeBank;
use crate::fft_processor::FftProcessor;
use crate::frame::AudioFrame;
use crate::ring_buffer::{drain, make_ring, RingConsumer};
use crate::SystemAudioCapture;

/// Handle to a running capture + DSP pipeline. Dropping it stops everything.
pub struct PipelineHandle {
    pub sample_rate: u32,
    quit: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl PipelineHandle {
    pub fn stop(&mut self) {
        self.quit.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for PipelineHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Wire capture -> ring -> DSP -> `sink` at FRAME_HZ.
///
/// `make_capture` is invoked *inside* the DSP thread: backends whose stream handle is
/// not `Send` (WASAPI's HANDLE) are therefore created and dropped on the same thread.
pub fn run_pipeline<C: SystemAudioCapture>(
    make_capture: impl FnOnce() -> C + Send + 'static,
    mut sink: impl FnMut(&AudioFrame) + Send + 'static,
) -> anyhow::Result<PipelineHandle> {
    let (prod, mut cons) = make_ring();
    let (res_tx, res_rx) = std::sync::mpsc::channel::<Result<u32, String>>();
    let quit = Arc::new(AtomicBool::new(false));
    let q = quit.clone();

    let thread = std::thread::spawn(move || {
        let mut capture = make_capture();
        match capture.start(prod) {
            Ok(info) => {
                let _ = res_tx.send(Ok(info.sample_rate));
                dsp_loop(&mut capture, &mut cons, info.sample_rate, &q, &mut sink);
            }
            Err(e) => {
                tracing::error!(error = %e, "system audio capture failed to start");
                let _ = res_tx.send(Err(e.to_string()));
            }
        }
        capture.stop();
    });

    let sample_rate = res_rx
        .recv()
        .map_err(|_| anyhow::anyhow!("capture thread died before reporting its sample rate"))?
        .map_err(anyhow::Error::msg)?;

    if quit.load(Ordering::Relaxed) {
        return Err(anyhow::anyhow!("pipeline cancelled during startup"));
    }

    Ok(PipelineHandle {
        sample_rate,
        quit,
        thread: Some(thread),
    })
}

fn dsp_loop<C: SystemAudioCapture>(
    capture: &mut C,
    cons: &mut RingConsumer,
    sample_rate: u32,
    quit: &AtomicBool,
    sink: &mut dyn FnMut(&AudioFrame),
) {
    let tick = Duration::from_nanos(1_000_000_000 / FRAME_HZ);
    let dt = 1.0 / FRAME_HZ as f32;

    let mut fft = FftProcessor::new();
    let mut extractor = BandExtractor::new();
    let mut band_env = EnvelopeBank::new(NUM_BANDS);
    let mut named_env = EnvelopeBank::new(5);
    let mut beat = BeatDetector::new(NUM_BANDS);

    let mut window = vec![0.0f32; FFT_SIZE];
    let mut scratch = vec![0.0f32; RING_CAPACITY];
    let mut band_f = [0.0f32; NUM_BANDS];
    let mut named = [0.0f32; 5];

    let start = Instant::now();
    while !quit.load(Ordering::Relaxed) {
        let t0 = Instant::now();
        let t = t0.duration_since(start).as_secs_f32();

        // Newest FFT_SIZE samples -> sliding window (no allocations in the loop).
        let got = drain(cons, &mut scratch);
        if got >= FFT_SIZE {
            window.copy_from_slice(&scratch[got - FFT_SIZE..got]);
        } else if got > 0 {
            window.copy_within(got..FFT_SIZE, 0);
            window[FFT_SIZE - got..].copy_from_slice(&scratch[..got]);
        }

        let rms = (window.iter().map(|s| s * s).sum::<f32>() / FFT_SIZE as f32).sqrt();
        let peak = window.iter().fold(0.0f32, |m, s| m.max(s.abs()));

        let spectrum = fft.process(&window);
        let centroid = extractor.extract(spectrum, sample_rate, &mut band_f, &mut named);

        // Beat detection on raw fractions for snappy onsets; visual bands get envelopes.
        let beat_info = beat.process(&band_f, t);
        let sm_bands = band_env.apply(&band_f, dt);
        let sm_named = named_env.apply(&named, dt);

        let mut bands = [0u8; NUM_BANDS];
        for (b, &v) in bands.iter_mut().zip(sm_bands) {
            *b = (v.clamp(0.0, 1.0) * 255.0) as u8;
        }

        sink(&AudioFrame {
            rms,
            peak,
            bass: sm_named[0],
            low_mid: sm_named[1],
            mid: sm_named[2],
            high: sm_named[3],
            air: sm_named[4],
            spectral_centroid: centroid,
            bpm_estimate: beat_info.bpm,
            beat_confidence: beat_info.confidence,
            beat: beat_info.beat as u8,
            bands,
            frame_sent_at_ns: t0.duration_since(start).as_nanos() as u64,
        });

        let elapsed = t0.elapsed();
        if elapsed < tick {
            std::thread::sleep(tick - elapsed);
        }
    }

    let _ = capture;
}