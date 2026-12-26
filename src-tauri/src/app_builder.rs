use std::sync::Arc;

use crate::{app_menu, app_updates, app_windows, hotkey_manager};

pub(crate) fn base_builder(
    hotkey_manager: Arc<hotkey_manager::HotkeyManager>,
) -> tauri::Builder<tauri::Wry> {
    let mut builder = tauri::Builder::default()
        .manage(hotkey_manager.clone())
        .manage(app_updates::PendingUpdate(std::sync::Mutex::new(None)))
        .on_menu_event(app_menu::handle_menu_event)
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_filter(|label| label == "main")
                .skip_initial_state("main")
                .with_state_flags(app_windows::main_window_state_flags())
                .build(),
        )
        .plugin(tauri_plugin_dialog::init());

    if app_updates::updater_is_configured() {
        builder = builder.plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(app_updates::updater_public_key())
                .build(),
        );
    }

    builder
}
