#[cfg(any(target_os = "windows", target_os = "linux"))]
pub(crate) mod cpal_common;

#[cfg(target_os = "windows")]
pub mod wasapi_capture;

#[cfg(target_os = "macos")]
pub mod coreaudio_capture;

#[cfg(target_os = "linux")]
pub mod pipewire_capture;
