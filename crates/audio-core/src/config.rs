/// FFT window size (samples).
pub const FFT_SIZE: usize = 2048;

/// Band frequency boundaries (Hz).
pub const BASS_LOW: f32 = 20.0;
pub const BASS_HIGH: f32 = 150.0;
pub const LOW_MID_LOW: f32 = 150.0;
pub const LOW_MID_HIGH: f32 = 500.0;
pub const MID_LOW: f32 = 500.0;
pub const MID_HIGH: f32 = 2000.0;
pub const HIGH_LOW: f32 = 2000.0;
pub const HIGH_HIGH: f32 = 8000.0;
pub const AIR_LOW: f32 = 8000.0;
pub const AIR_HIGH: f32 = 16000.0;

/// Frequency range for the 32 log-spaced sub-bands.
pub const BAND_RANGE_LOW: f32 = 20.0;
pub const BAND_RANGE_HIGH: f32 = 16000.0;

/// Number of log-spaced sub-bands.
pub const NUM_BANDS: usize = 32;

/// Envelope time constants (seconds).
pub const ATTACK_TAU: f32 = 0.010;  // 10 ms
pub const RELEASE_TAU: f32 = 0.120; // 120 ms

/// Beat detection cooldown (seconds).
pub const BEAT_COOLDOWN: f32 = 0.200;

/// Ring buffer capacity (samples).
/// shortcut: fixed 8192 covers a 60 Hz drain at up to 96 kHz capture; upgrade to
/// dynamic sizing only if we add configurable frame pacing.
pub const RING_CAPACITY: usize = 8192;

/// AudioFrame emission rate (Hz).
pub const FRAME_HZ: u64 = 60;

/// BPM estimate clamp.
pub const BPM_MIN: f32 = 40.0;
pub const BPM_MAX: f32 = 200.0;
