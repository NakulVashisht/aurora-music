//! M1 hardware proof: plays a 440 Hz tone out the default device and captures it back
//! through WASAPI loopback, printing AudioFrame stats.
//!
//! Run: cargo run -p audio-core --example loopback_probe --release

#[cfg(not(target_os = "windows"))]
fn main() {
    println!("loopback_probe is Windows-only (WASAPI loopback)");
}

#[cfg(target_os = "windows")]
fn main() -> anyhow::Result<()> {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use audio_core::capture::wasapi_capture::WasapiLoopback;
    use audio_core::pipeline::run_pipeline;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

    // 1. Render a 1000 Hz tone so the loopback has something deterministic to capture.
    // The tone MUST be generated at the same rate the OS mix runs at, otherwise the
    // measured centroid is scaled by the resample ratio.
    let host = cpal::default_host();
    let device = host.default_output_device().expect("no output device");
    println!("output device: {}", device.name()?);
    let config = device
        .supported_output_configs()?
        .filter(|c| {
            c.sample_format() == cpal::SampleFormat::F32
                && c.min_sample_rate().0 <= 48000
                && c.max_sample_rate().0 >= 48000
        })
        .map(|c| c.with_sample_rate(cpal::SampleRate(48000)).config())
        .next()
        .unwrap_or_else(|| {
            device
                .supported_output_configs()
                .ok()
                .and_then(|it| {
                    it.filter(|c| c.sample_format() == cpal::SampleFormat::F32)
                        .max_by_key(|c| c.max_sample_rate())
                })
                .map(|c| c.with_max_sample_rate().config())
                .expect("no F32 output config")
        });
    let tone_rate = config.sample_rate.0;
    let tone_ch = config.channels.max(1) as usize;
    println!("tone stream @ {tone_rate} Hz, {tone_ch} ch");
    let mut phase = 0.0f64;
    let tone = device.build_output_stream::<f32, _, _>(
        &config,
        move |data: &mut [f32], _| {
            // cpal delivers interleaved samples: advance the phase once per FRAME.
            for frame in data.chunks_mut(tone_ch) {
                phase += 2.0 * std::f64::consts::PI * 1000.0 / tone_rate as f64;
                let v = (phase.sin() * 0.3) as f32;
                for s in frame {
                    *s = v;
                }
            }
        },
        |e| eprintln!("tone error: {e}"),
        None,
    )?;
    tone.play()?;

    // 2. Capture the same output via loopback through the full pipeline.
    let frames = Arc::new(AtomicU32::new(0));
    let heard = Arc::new(AtomicBool::new(false));
    let f2 = frames.clone();
    let h2 = heard.clone();

    let handle = run_pipeline(WasapiLoopback::new, move |frame| {
        let n = f2.fetch_add(1, Ordering::Relaxed);
        if frame.rms > 0.01 {
            h2.store(true, Ordering::Relaxed);
        }
        if n.is_multiple_of(30) {
            println!(
                "rms={:.4} peak={:.4} bass={:.2} low_mid={:.2} mid={:.2} centroid={:.0}Hz bands[{}..]={:?}",
                frame.rms,
                frame.peak,
                frame.bass,
                frame.low_mid,
                frame.mid,
                frame.spectral_centroid,
                15,
                &frame.bands[15..20]
            );
        }
    })?;
    println!("capture live @ {} Hz", handle.sample_rate);

    std::thread::sleep(Duration::from_secs(4));
    drop(handle); // stops DSP + capture

    let total = frames.load(Ordering::Relaxed);
    if heard.load(Ordering::Relaxed) {
        println!("LOOPBACK OK: {total} frames captured with tone present");
        Ok(())
    } else {
        anyhow::bail!("NO AUDIO CAPTURED ({total} frames, rms stayed silent)");
    }
}
