use std::sync::Arc;

use rustfft::{num_complex::Complex, Fft};

use crate::config::FFT_SIZE;

/// Hann-windowed forward FFT producing a power spectrum (FFT_SIZE/2 + 1 bins).
pub struct FftProcessor {
    fft: Arc<dyn Fft<f32>>,
    hann: Vec<f32>,
    buf: Vec<Complex<f32>>,
    power: Vec<f32>,
}

impl Default for FftProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl FftProcessor {
    pub fn new() -> Self {
        let mut planner = rustfft::FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let hann = (0..FFT_SIZE)
            .map(|i| {
                0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos())
            })
            .collect();
        Self {
            fft,
            hann,
            buf: vec![Complex::new(0.0f32, 0.0); FFT_SIZE],
            power: vec![0.0; FFT_SIZE / 2 + 1],
        }
    }

    /// Compute the power spectrum of `window` (must be FFT_SIZE long) into an internal buffer.
    /// Hann coherent gain (0.5) is compensated by scaling power x4.
    pub fn process(&mut self, window: &[f32]) -> &[f32] {
        for i in 0..FFT_SIZE {
            self.buf[i] = Complex::new(window[i] * self.hann[i], 0.0);
        }
        self.fft.process(&mut self.buf);
        for (k, c) in self.buf[..self.power.len()].iter().enumerate() {
            self.power[k] = (c.re * c.re + c.im * c.im) * 4.0;
        }
        &self.power
    }

    pub fn bins(&self) -> usize {
        self.power.len()
    }
}
