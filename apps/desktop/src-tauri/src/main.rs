mod audio;
mod lyrics;
mod nowplaying;
mod tray;
mod windows;

use tauri::Manager;

fn main() {
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .manage(audio::AudioEngine::default())
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_filename("aurora-window-state")
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .setup(|app| {
            // Registered here (not in the chain) so a shortcut conflict fails loudly.
            let shortcuts = tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    use tauri_plugin_global_shortcut::ShortcutState;
                    if event.state() == ShortcutState::Pressed {
                        windows::toggle_window(app, "orb");
                    }
                })
                .with_shortcut("Ctrl+Shift+A")?
                .build();
            app.handle().plugin(shortcuts)?;

            tray::setup_tray(app)?;
            nowplaying::spawn(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            audio::subscribe_audio,
            audio::audio_status,
            audio::stop_audio,
            lyrics::fetch_lyrics,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Aurora Music");
}
