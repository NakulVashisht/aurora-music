use std::collections::VecDeque;

use crate::config::{BEAT_COOLDOWN, BPM_MAX, BPM_MIN};

const HISTORY: usize = 120; // ~2 s at 60 Hz
const IOI_WINDOW: usize = 8;
/// Absolute floor on spectral flux (band-fraction units) so steady tones never trigger.
const FLUX_FLOOR: f32 = 0.12;

pub struct BeatInfo {
    pub beat: bool,
    pub confidence: u8,
    pub bpm: f32,
}

/// Spectral-flux beat detector over the 32 band fractions.
/// Adaptive threshold = median + 2 * mean-abs-deviation of recent flux, with a floor.
pub struct BeatDetector {
    prev: Vec<f32>,
    flux_hist: VecDeque<f32>,
    iois: VecDeque<f32>,
    last_beat_t: f32,
}

impl BeatDetector {
    pub fn new(bands: usize) -> Self {
        Self {
            prev: vec![0.0; bands],
            flux_hist: VecDeque::with_capacity(HISTORY),
            iois: VecDeque::with_capacity(IOI_WINDOW),
            last_beat_t: f32::NEG_INFINITY,
        }
    }

    pub fn process(&mut self, bands: &[f32], t: f32) -> BeatInfo {
        let mut flux = 0.0f32;
        for (p, &b) in self.prev.iter_mut().zip(bands) {
            flux += (b - *p).max(0.0);
            *p = b;
        }

        self.flux_hist.push_back(flux);
        if self.flux_hist.len() > HISTORY {
            self.flux_hist.pop_front();
        }

        let mut sorted: Vec<f32> = self.flux_hist.iter().copied().collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = sorted[sorted.len() / 2];
        let mad = sorted.iter().map(|f| (f - median).abs()).sum::<f32>() / sorted.len() as f32;

        let ready = sorted.len() >= 30;
        let threshold = median + (2.0 * mad).max(FLUX_FLOOR);
        let on_beat = ready && flux > threshold && (t - self.last_beat_t) > BEAT_COOLDOWN;

        if on_beat {
            if self.last_beat_t.is_finite() {
                self.iois.push_back(t - self.last_beat_t);
                if self.iois.len() > IOI_WINDOW {
                    self.iois.pop_front();
                }
            }
            self.last_beat_t = t;
        }

        let bpm = if self.iois.len() >= 2 {
            let mut ioi: Vec<f32> = self.iois.iter().copied().collect();
            ioi.sort_by(|a, b| a.partial_cmp(b).unwrap());
            (60.0 / ioi[ioi.len() / 2]).clamp(BPM_MIN, BPM_MAX)
        } else {
            0.0
        };

        let confidence = if on_beat {
            ((flux / threshold - 1.0) * 150.0).clamp(20.0, 255.0) as u8
        } else {
            0
        };

        BeatInfo {
            beat: on_beat,
            confidence,
            bpm,
        }
    }
}
