use crate::windows;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};

pub fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let show_orb = MenuItem::with_id(app, "show_orb", "Show Orb", true, None::<&str>)?;
    let lyrics = MenuItem::with_id(app, "lyrics", "Lyrics", true, None::<&str>)?;
    let pairplay = MenuItem::with_id(app, "pairplay", "Pair Play", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let sep = tauri::menu::MenuItem::with_id(app, "sep", "---", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_orb, &lyrics, &pairplay, &settings, &sep, &quit])?;

    let icon = tauri::include_image!("./icons/icon-32.png");

    TrayIconBuilder::new()
        .icon(icon)
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show_orb" => windows::toggle_window(app, "orb"),
            "lyrics" | "settings" => windows::toggle_window(app, "main"),
            "pairplay" => windows::toggle_window(app, "main"),
            "quit" => {
                if let Some(w) = app.get_webview_window("orb") {
                    let _ = w.close();
                }
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.close();
                }
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}
