use crate::config::*;

/// Extracts the 5 named bands and 32 log-spaced sub-bands as energy fractions (0..1)
/// from a power spectrum, plus the spectral centroid (Hz).
pub struct BandExtractor {
    named: [(f32, f32); 5],
}

/// Log-spaced edge frequency of sub-band `i` (20 Hz .. 16 kHz).
pub fn band_edge(i: usize) -> f32 {
    BAND_RANGE_LOW * ((BAND_RANGE_HIGH / BAND_RANGE_LOW).ln() * i as f32 / NUM_BANDS as f32).exp()
}

impl Default for BandExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl BandExtractor {
    pub fn new() -> Self {
        Self {
            named: [
                (BASS_LOW, BASS_HIGH),
                (LOW_MID_LOW, LOW_MID_HIGH),
                (MID_LOW, MID_HIGH),
                (HIGH_LOW, HIGH_HIGH),
                (AIR_LOW, AIR_HIGH),
            ],
        }
    }
    #[inline]
    fn bin_freq(bin: usize, sample_rate: u32) -> f32 {
        bin as f32 * sample_rate as f32 / FFT_SIZE as f32
    }

    /// Writes `bands_out` (NUM_BANDS fractions) and `named_out` (5 fractions); returns centroid Hz.
    pub fn extract(
        &mut self,
        power: &[f32],
        sample_rate: u32,
        bands_out: &mut [f32],
        named_out: &mut [f32],
    ) -> f32 {
        bands_out.fill(0.0);
        named_out.fill(0.0);

        let total: f32 = power.iter().skip(1).sum();
        if total < 1e-12 {
            return 0.0;
        }

        let mut sums = [0.0f32; 5];
        let mut weighted = 0.0f32;

        for (bin, &p) in power.iter().skip(1).enumerate() {
            if p == 0.0 {
                continue;
            }
            let f = Self::bin_freq(bin + 1, sample_rate);
            if f > AIR_HIGH {
                break;
            }
            weighted += f * p;
            for (i, &(lo, hi)) in self.named.iter().enumerate() {
                if f >= lo && f < hi {
                    sums[i] += p;
                    break;
                }
            }
            if f >= BAND_RANGE_LOW {
                let idx = ((f / BAND_RANGE_LOW).ln() / (BAND_RANGE_HIGH / BAND_RANGE_LOW).ln()
                    * NUM_BANDS as f32) as usize;
                bands_out[idx.min(NUM_BANDS - 1)] += p;
            }
        }

        for (i, &s) in sums.iter().enumerate() {
            named_out[i] = (s / total).min(1.0);
        }
        for v in bands_out.iter_mut() {
            *v = (*v / total).min(1.0);
        }

        weighted / total
    }
}
