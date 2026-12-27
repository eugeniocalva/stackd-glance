#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod engine;
mod platform;
mod settings;
mod stats;

fn main() {
    let builder = tauri::Builder::default();
    // A second start opens the panel of the first. The Mac does this by itself.
    #[cfg(windows)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| app::open_panel(app)))
        .plugin(tauri_plugin_autostart::Builder::new().build());
    builder
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            app::hello, app::ready, app::change, app::press, app::pause, app::login, app::week, app::forget
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            Ok(app::start(app.handle())?)
        })
        .build(tauri::generate_context!())
        .expect("Stack'd Glance could not start")
        .run(|_app, event| match event {
            // Closing the last window is not quitting. Only "Quit" gives a code.
            tauri::RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => app::open_panel(_app),
            _ => {}
        });
}
