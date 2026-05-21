use serde::{Deserialize, Serialize};
use tauri::{State, command, AppHandle};
use crate::app_state::{AppState, AppLockState};
use crate::crypto::{self, EncryptedData};
use crate::database::{self, DbState, NewPasswordEntry, PasswordEntry};
use crate::events::emit_lock_state_changed;

#[derive(Serialize, Deserialize, Debug)]
pub struct AddPasswordRequest {
    pub website: String,
    pub username: String,
    pub password: String,
    pub master_password: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DecryptRequest {
    pub encrypted: EncryptedData,
    pub master_password: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    pub fn err(error: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error.to_string()),
        }
    }
}

fn get_effective_password(
    provided: Option<String>,
    app_state: &State<'_, AppState>,
) -> Result<String, String> {
    if let Some(p) = provided {
        Ok(p)
    } else {
        app_state.get_master_password()
            .ok_or_else(|| "App is locked. Please unlock first.".to_string())
    }
}

fn require_unlocked(app_state: &State<'_, AppState>) -> Result<(), String> {
    if !app_state.is_unlocked() {
        return Err("App is locked. Please unlock first.".to_string());
    }
    Ok(())
}

#[command]
pub async fn init_database(
    db_state: State<'_, DbState>,
    app_state: State<'_, AppState>,
    app: AppHandle,
) -> ApiResponse<String> {
    let app_dir = app
        .path_resolver()
        .app_data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    
    match database::DbState::init(&db_state, app_dir) {
        Ok(_) => {
            match database::get_master_password_hash(&db_state) {
                Ok(Some(_)) => {
                    app_state.set_lock_state(AppLockState::Locked);
                }
                Ok(None) => {
                    app_state.set_lock_state(AppLockState::NeedsSetup);
                }
                Err(_) => {
                    app_state.set_lock_state(AppLockState::NeedsSetup);
                }
            }
            emit_lock_state_changed(&app, app_state.get_lock_state());
            ApiResponse::ok("Database initialized".to_string())
        }
        Err(e) => ApiResponse::err(&e.to_string()),
    }
}

#[command]
pub async fn set_master_password(
    db_state: State<'_, DbState>,
    app_state: State<'_, AppState>,
    master_password: String,
    app: AppHandle,
) -> ApiResponse<String> {
    match crypto::hash_master_password(&master_password) {
        Ok((hash, salt)) => {
            match database::save_master_password(&db_state, &hash, &salt) {
                Ok(_) => {
                    app_state.set_master_password(&master_password);
                    emit_lock_state_changed(&app, AppLockState::Unlocked);
                    ApiResponse::ok("Master password set".to_string())
                }
                Err(e) => ApiResponse::err(&e.to_string()),
            }
        }
        Err(e) => ApiResponse::err(&e.to_string()),
    }
}

#[command]
pub async fn verify_master_password(
    db_state: State<'_, DbState>,
    master_password: String,
) -> ApiResponse<bool> {
    match database::get_master_password_hash(&db_state) {
        Ok(Some((stored_hash, _salt))) => {
            use argon2::{Argon2, PasswordVerifier, PasswordHash};
            
            match PasswordHash::new(&stored_hash) {
                Ok(parsed_hash) => {
                    let argon2 = Argon2::default();
                    let is_valid = argon2
                        .verify_password(master_password.as_bytes(), &parsed_hash)
                        .is_ok();
                    ApiResponse::ok(is_valid)
                }
                Err(e) => ApiResponse::err(&e.to_string()),
            }
        }
        Ok(None) => ApiResponse::err("No master password set"),
        Err(e) => ApiResponse::err(&e.to_string()),
    }
}

#[command]
pub async fn unlock_with_password(
    db_state: State<'_, DbState>,
    app_state: State<'_, AppState>,
    master_password: String,
    app: AppHandle,
) -> ApiResponse<bool> {
    let verify_result = verify_master_password(db_state, master_password.clone()).await;
    
    if verify_result.success && verify_result.data.unwrap_or(false) {
        app_state.set_master_password(&master_password);
        emit_lock_state_changed(&app, AppLockState::Unlocked);
        ApiResponse::ok(true)
    } else {
        ApiResponse::err("Invalid master password")
    }
}

#[command]
pub async fn lock_app(
    app_state: State<'_, AppState>,
    app: AppHandle,
) -> ApiResponse<String> {
    app_state.lock();
    emit_lock_state_changed(&app, AppLockState::Locked);
    ApiResponse::ok("App locked".to_string())
}

#[command]
pub async fn get_lock_state(
    app_state: State<'_, AppState>,
) -> ApiResponse<String> {
    let state = app_state.get_lock_state();
    let state_str = match state {
        AppLockState::Unlocked => "unlocked",
        AppLockState::Locked => "locked",
        AppLockState::NeedsSetup => "needs_setup",
    };
    ApiResponse::ok(state_str.to_string())
}

#[command]
pub async fn set_auto_lock_timeout(
    app_state: State<'_, AppState>,
    seconds: u64,
) -> ApiResponse<String> {
    app_state.set_auto_lock_timeout(seconds);
    ApiResponse::ok(format!("Auto-lock timeout set to {} seconds", seconds))
}

#[command]
pub async fn add_password(
    db_state: State<'_, DbState>,
    app_state: State<'_, AppState>,
    request: AddPasswordRequest,
) -> ApiResponse<i64> {
    if let Err(e) = require_unlocked(&app_state) {
        return ApiResponse::err(&e);
    }
    
    let master_password = match get_effective_password(request.master_password, &app_state) {
        Ok(p) => p,
        Err(e) => return ApiResponse::err(&e),
    };
    
    match crypto::encrypt_password(&master_password, &request.password) {
        Ok(encrypted_data) => {
            let entry = NewPasswordEntry {
                website: request.website,
                username: request.username,
                encrypted_data,
            };
            match database::add_password(&db_state, entry) {
                Ok(id) => {
                    app_state.update_activity();
                    ApiResponse::ok(id)
                }
                Err(e) => ApiResponse::err(&e.to_string()),
            }
        }
        Err(e) => ApiResponse::err(&e.to_string()),
    }
}

#[command]
pub async fn get_passwords(
    db_state: State<'_, DbState>,
    app_state: State<'_, AppState>,
) -> ApiResponse<Vec<PasswordEntry>> {
    if let Err(e) = require_unlocked(&app_state) {
        return ApiResponse::err(&e);
    }
    
    match database::get_all_passwords(&db_state) {
        Ok(passwords) => {
            app_state.update_activity();
            ApiResponse::ok(passwords)
        }
        Err(e) => ApiResponse::err(&e.to_string()),
    }
}

#[command]
pub async fn delete_password(
    db_state: State<'_, DbState>,
    app_state: State<'_, AppState>,
    id: i64,
) -> ApiResponse<String> {
    if let Err(e) = require_unlocked(&app_state) {
        return ApiResponse::err(&e);
    }
    
    match database::delete_password(&db_state, id) {
        Ok(_) => {
            app_state.update_activity();
            ApiResponse::ok("Password deleted".to_string())
        }
        Err(e) => ApiResponse::err(&e.to_string()),
    }
}

#[command]
pub async fn decrypt_password(
    app_state: State<'_, AppState>,
    request: DecryptRequest,
) -> ApiResponse<String> {
    if let Err(e) = require_unlocked(&app_state) {
        return ApiResponse::err(&e);
    }
    
    let master_password = match get_effective_password(request.master_password, &app_state) {
        Ok(p) => p,
        Err(e) => return ApiResponse::err(&e),
    };
    
    match crypto::decrypt_password(&master_password, &request.encrypted) {
        Ok(password) => {
            app_state.update_activity();
            ApiResponse::ok(password)
        }
        Err(e) => ApiResponse::err(&e.to_string()),
    }
}

#[command]
pub async fn check_password_health(
    db_state: State<'_, DbState>,
    app_state: State<'_, AppState>,
) -> ApiResponse<crate::password_health::HealthCheckResult> {
    if let Err(e) = require_unlocked(&app_state) {
        return ApiResponse::err(&e);
    }

    let master_password = match app_state.get_master_password() {
        Some(p) => p,
        None => return ApiResponse::err("App is locked. Please unlock first."),
    };

    let password_entries = match database::get_all_passwords(&db_state) {
        Ok(entries) => entries,
        Err(e) => return ApiResponse::err(&e.to_string()),
    };

    let mut passwords_with_plaintext = Vec::new();

    for entry in password_entries {
        match crypto::decrypt_password(
            &master_password,
            &crate::crypto::EncryptedData {
                ciphertext: entry.encrypted_password,
                nonce: entry.nonce,
                salt: entry.salt,
            },
        ) {
            Ok(plaintext) => {
                passwords_with_plaintext.push((entry.id, entry.website, entry.username, plaintext));
            }
            Err(_) => continue,
        }
    }

    let result = crate::password_health::analyze_passwords(&passwords_with_plaintext);
    app_state.update_activity();
    ApiResponse::ok(result)
}
