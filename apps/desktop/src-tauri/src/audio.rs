use std::sync::{Arc, Mutex};

use audio_core::pipeline::{run_pipeline, PipelineHandle};
use audio_core::AudioFrame;
use tauri::ipc::{Channel, Response};
use tauri::State;

/// Managed Tauri state: one DSP pipeline, fan-out to every subscribed window.
#[derive(Default)]
pub struct AudioEngine {
    subs: Arc<Mutex<Vec<Channel<Response>>>>,
    pipeline: Mutex<Option<PipelineHandle>>,
}

#[cfg(target_os = "windows")]
fn make_capture() -> audio_core::capture::wasapi_capture::WasapiLoopback {
    audio_core::capture::wasapi_capture::WasapiLoopback::new()
}

#[cfg(target_os = "linux")]
fn make_capture() -> audio_core::capture::pipewire_capture::PipeWireCapture {
    audio_core::capture::pipewire_capture::PipeWireCapture::new()
}

#[cfg(target_os = "macos")]
fn make_capture() -> audio_core::capture::coreaudio_capture::CoreAudioCapture {
    audio_core::capture::coreaudio_capture::CoreAudioCapture::new()
}

/// Subscribe a window to the 60 Hz AudioFrame stream and make sure the pipeline runs.
/// The channel payload is the raw 78-byte frame -> ArrayBuffer in JS.
#[tauri::command]
pub fn subscribe_audio(
    engine: State<'_, AudioEngine>,
    on_frame: Channel<Response>,
) -> Result<AudioStatus, String> {
    let mut subs = engine.subs.lock().unwrap();
    // A dropped JS channel shows up as a failed send later; keep the list small anyway.
    if !subs.iter().any(|c| c.id() == on_frame.id()) {
        subs.push(on_frame);
    }
    drop(subs);

    let mut pipe = engine.pipeline.lock().unwrap();
    if pipe.is_none() {
        let subs = engine.subs.clone();
        let handle = run_pipeline(make_capture, move |frame: &AudioFrame| {
            let mut buf = [0u8; AudioFrame::WIRE_SIZE];
            frame.pack(&mut buf);
            let mut subs = subs.lock().unwrap();
            subs.retain(|ch| match ch.send(Response::new(buf.to_vec())) {
                Ok(()) => true,
                Err(e) => {
                    tracing::debug!(error = %e, "dropping dead audio channel");
                    false
                }
            });
        })
        .map_err(|e| e.to_string())?;
        let sample_rate = handle.sample_rate;
        tracing::info!(sample_rate, "audio pipeline started");
        *pipe = Some(handle);
    }

    let running = pipe.is_some();
    let sample_rate = pipe.as_ref().map(|p| p.sample_rate).unwrap_or(0);
    Ok(AudioStatus { running, sample_rate, subscribers: engine.subs.lock().unwrap().len() })
}

#[tauri::command]
pub fn audio_status(engine: State<'_, AudioEngine>) -> AudioStatus {
    let pipe = engine.pipeline.lock().unwrap();
    AudioStatus {
        running: pipe.is_some(),
        sample_rate: pipe.as_ref().map(|p| p.sample_rate).unwrap_or(0),
        subscribers: engine.subs.lock().unwrap().len(),
    }
}

/// Stop capture (e.g. orb hidden and no other window needs frames).
#[tauri::command]
pub fn stop_audio(engine: State<'_, AudioEngine>) -> AudioStatus {
    if let Some(mut p) = engine.pipeline.lock().unwrap().take() {
        p.stop();
    }
    AudioStatus { running: false, sample_rate: 0, subscribers: engine.subs.lock().unwrap().len() }
}

#[derive(serde::Serialize)]
pub struct AudioStatus {
    pub running: bool,
    pub sample_rate: u32,
    pub subscribers: usize,
}
