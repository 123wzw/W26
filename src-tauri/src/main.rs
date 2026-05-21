mod app_state;
mod crypto;
mod database;
mod commands;
mod events;
mod password_health;

use tauri::Manager;

fn main() {
    let app = tauri::Builder::default()
        .manage(database::DbState::default())
        .manage(app_state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::add_password,
            commands::get_passwords,
            commands::delete_password,
            commands::init_database,
            commands::set_master_password,
            commands::verify_master_password,
            commands::unlock_with_password,
            commands::lock_app,
            commands::get_lock_state,
            commands::set_auto_lock_timeout,
            commands::check_password_health,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| {
        events::handle_app_event(app_handle, &event);
    });
}
