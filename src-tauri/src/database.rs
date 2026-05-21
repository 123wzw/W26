use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;
use thiserror::Error;

use crate::crypto::EncryptedData;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database error: {0}")]
    DatabaseError(#[from] rusqlite::Error),
    #[error("Database not initialized")]
    NotInitialized,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PasswordEntry {
    pub id: i64,
    pub website: String,
    pub username: String,
    pub encrypted_password: String,
    pub nonce: String,
    pub salt: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewPasswordEntry {
    pub website: String,
    pub username: String,
    pub encrypted_data: EncryptedData,
}

pub struct DbState {
    pub conn: Mutex<Option<Connection>>,
}

impl Default for DbState {
    fn default() -> Self {
        Self {
            conn: Mutex::new(None),
        }
    }
}

impl DbState {
    pub fn init(&self, app_dir: PathBuf) -> Result<(), DbError> {
        std::fs::create_dir_all(&app_dir).map_err(|e| {
            rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CANTOPEN),
                Some(format!("Failed to create app directory: {}", e)),
            )
        })?;
        
        let db_path = app_dir.join("passwords.db");
        let conn = Connection::open(db_path)?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS passwords (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                website TEXT NOT NULL,
                username TEXT NOT NULL,
                encrypted_password TEXT NOT NULL,
                nonce TEXT NOT NULL,
                salt TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS master_password (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                hash TEXT NOT NULL,
                salt TEXT NOT NULL
            )",
            [],
        )?;
        
        let mut guard = self.conn.lock().unwrap();
        *guard = Some(conn);
        
        Ok(())
    }
    
    fn get_conn(&self) -> Result<std::sync::MutexGuard<'_, Option<Connection>>, DbError> {
        let guard = self.conn.lock().unwrap();
        if guard.is_none() {
            return Err(DbError::NotInitialized);
        }
        Ok(guard)
    }
}

pub fn add_password(
    state: &State<'_, DbState>,
    entry: NewPasswordEntry,
) -> Result<i64, DbError> {
    let guard = state.get_conn()?;
    let conn = guard.as_ref().unwrap();
    
    conn.execute(
        "INSERT INTO passwords (website, username, encrypted_password, nonce, salt)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            entry.website,
            entry.username,
            entry.encrypted_data.ciphertext,
            entry.encrypted_data.nonce,
            entry.encrypted_data.salt,
        ],
    )?;
    
    Ok(conn.last_insert_rowid())
}

pub fn get_all_passwords(state: &State<'_, DbState>) -> Result<Vec<PasswordEntry>, DbError> {
    let guard = state.get_conn()?;
    let conn = guard.as_ref().unwrap();
    
    let mut stmt = conn.prepare(
        "SELECT id, website, username, encrypted_password, nonce, salt, created_at
         FROM passwords ORDER BY created_at DESC",
    )?;
    
    let entries = stmt.query_map([], |row| {
        Ok(PasswordEntry {
            id: row.get(0)?,
            website: row.get(1)?,
            username: row.get(2)?,
            encrypted_password: row.get(3)?,
            nonce: row.get(4)?,
            salt: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;
    
    let mut result = Vec::new();
    for entry in entries {
        result.push(entry?);
    }
    
    Ok(result)
}

pub fn delete_password(state: &State<'_, DbState>, id: i64) -> Result<(), DbError> {
    let guard = state.get_conn()?;
    let conn = guard.as_ref().unwrap();
    
    conn.execute("DELETE FROM passwords WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn save_master_password(
    state: &State<'_, DbState>,
    hash: &str,
    salt: &str,
) -> Result<(), DbError> {
    let guard = state.get_conn()?;
    let conn = guard.as_ref().unwrap();
    
    conn.execute(
        "INSERT OR REPLACE INTO master_password (id, hash, salt) VALUES (1, ?1, ?2)",
        params![hash, salt],
    )?;
    
    Ok(())
}

pub fn get_master_password_hash(state: &State<'_, DbState>) -> Result<Option<(String, String)>, DbError> {
    let guard = state.get_conn()?;
    let conn = guard.as_ref().unwrap();
    
    let result: Option<(String, String)> = conn
        .query_row(
            "SELECT hash, salt FROM master_password WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    
    Ok(result)
}
