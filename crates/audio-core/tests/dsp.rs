//! M1 DSP integration tests: synthetic signals through the real FFT/band/beat chain.

use audio_core::bands::BandExtractor;
use audio_core::beat_detector::BeatDetector;
use audio_core::config::*;
use audio_core::envelopes::Envelope;
use audio_core::fft_processor::FftProcessor;

/// 16 kHz lets every FFT bin cover 8 Hz, so synthetic tones land predictably.
const SR: u32 = 16384;

fn gen_tone(freq: f32, amp: f32, samples: usize) -> Vec<f32> {
    (0..samples)
        .map(|i| amp * (2.0 * std::f32::consts::PI * freq * i as f32 / SR as f32).sin())
        .collect()
}

/// Push `samples` into a sliding window of FFT_SIZE.
fn slide(window: &mut [f32], samples: &[f32]) {
    window.copy_within(samples.len()..FFT_SIZE, 0);
    window[FFT_SIZE - samples.len()..].copy_from_slice(samples);
}

#[test]
fn sine_lands_in_expected_band() {
    let mut fft = FftProcessor::new();
    let mut extractor = BandExtractor::new();
    let mut bands = [0.0f32; NUM_BANDS];
    let mut named = [0.0f32; 5];

    let window = gen_tone(1000.0, 0.5, FFT_SIZE);
    let spectrum = fft.process(&window);
    let centroid = extractor.extract(spectrum, SR, &mut bands, &mut named);

    // 1000 Hz sits in the 500..2000 "mid" named band.
    assert!(named[2] > 0.9, "mid fraction was {}", named[2]);
    assert!(named[0] < 0.02, "bass fraction was {}", named[0]);
    assert!(named[4] < 0.02, "air fraction was {}", named[4]);
    assert!((centroid - 1000.0).abs() < 80.0, "centroid was {centroid}");
    assert!(bands.iter().copied().fold(0.0f32, f32::max) > 0.8, "no sub-band carried the tone");
}

#[test]
fn bass_tone_stays_in_bass() {
    let mut fft = FftProcessor::new();
    let mut extractor = BandExtractor::new();
    let mut bands = [0.0f32; NUM_BANDS];
    let mut named = [0.0f32; 5];

    let window = gen_tone(80.0, 0.5, FFT_SIZE);
    let spectrum = fft.process(&window);
    extractor.extract(spectrum, SR, &mut bands, &mut named);
    assert!(named[0] > 0.9, "bass fraction was {}", named[0]);
    assert!(named[2] < 0.02, "mid fraction was {}", named[2]);
}

#[test]
fn beats_fire_on_onsets_and_estimate_bpm() {
    let mut fft = FftProcessor::new();
    let mut extractor = BandExtractor::new();
    let mut beat = BeatDetector::new(NUM_BANDS);
    let mut bands = [0.0f32; NUM_BANDS];
    let mut named = [0.0f32; 5];

    // 8 s at 60 Hz frames; tone blocks every 30 frames => onset every 0.5 s => 120 BPM.
    let per_frame = (SR as usize) / FRAME_HZ as usize; // 273 samples
    let total = per_frame * 480 + FFT_SIZE;
    let mut signal = vec![0.0f32; total];
    let tone = gen_tone(440.0, 0.5, per_frame * 15);
    for block in 0..16 {
        let start = block * per_frame * 30;
        signal[start..start + tone.len()].copy_from_slice(&tone);
    }

    let mut window = vec![0.0f32; FFT_SIZE];
    let mut beats = 0;
    let mut bpm = 0.0;
    for frame in 0..480 {
        slide(&mut window, &signal[frame * per_frame..frame * per_frame + per_frame]);
        let spectrum = fft.process(&window);
        extractor.extract(spectrum, SR, &mut bands, &mut named);
        let info = beat.process(&bands, frame as f32 / FRAME_HZ as f32);
        if info.beat {
            beats += 1;
            bpm = info.bpm;
        }
    }

    // 16 onsets; allow misses from warm-up/cooldown but most must be caught.
    assert!(beats >= 12, "only {beats} beats detected");
    assert!(bpm > 100.0 && bpm < 145.0, "bpm estimate was {bpm}");
}

#[test]
fn constant_tone_produces_no_beats() {
    let mut fft = FftProcessor::new();
    let mut extractor = BandExtractor::new();
    let mut beat = BeatDetector::new(NUM_BANDS);
    let mut bands = [0.0f32; NUM_BANDS];
    let mut named = [0.0f32; 5];

    let per_frame = (SR as usize) / FRAME_HZ as usize;
    let signal = gen_tone(440.0, 0.5, per_frame * 480 + FFT_SIZE);
    let mut window = vec![0.0f32; FFT_SIZE];
    let mut beats = 0;
    for frame in 0..480 {
        slide(&mut window, &signal[frame * per_frame..frame * per_frame + per_frame]);
        let spectrum = fft.process(&window);
        extractor.extract(spectrum, SR, &mut bands, &mut named);
        if beat.process(&bands, frame as f32 / FRAME_HZ as f32).beat {
            beats += 1;
        }
    }
    assert_eq!(beats, 0, "steady tone must not trigger beats");
}

#[test]
fn envelope_attack_is_fast_release_is_slow() {
    let dt = 1.0 / FRAME_HZ as f32;
    let mut e = Envelope::default();
    let _ = e.smooth(1.0, dt);
    let a2 = e.smooth(1.0, dt);
    assert!(a2 > 0.9, "attack too slow: {a2}");

    e.smooth(0.0, dt);
    e.smooth(0.0, dt);
    let r3 = e.smooth(0.0, dt);
    assert!(r3 > 0.6, "release too fast: {r3}");
}
