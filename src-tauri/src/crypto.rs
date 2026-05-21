use argon2::{
    password_hash::{rand_core::OsRng, SaltString},
    Argon2, PasswordHasher,
};
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng as AesOsRng},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose, Engine as _};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Encryption failed: {0}")]
    EncryptionError(String),
    #[error("Decryption failed: {0}")]
    DecryptionError(String),
    #[error("Key derivation failed: {0}")]
    KeyDerivationError(String),
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EncryptedData {
    pub ciphertext: String,
    pub nonce: String,
    pub salt: String,
}

pub fn derive_key(master_password: &str, salt: &[u8]) -> Result<[u8; 32], CryptoError> {
    let argon2 = Argon2::default();
    let mut key = [0u8; 32];
    
    argon2
        .hash_password_into(master_password.as_bytes(), salt, &mut key)
        .map_err(|e| CryptoError::KeyDerivationError(e.to_string()))?;
    
    Ok(key)
}

pub fn encrypt_password(
    master_password: &str,
    password: &str,
) -> Result<EncryptedData, CryptoError> {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    
    let key = derive_key(master_password, &salt)?;
    let cipher = Aes256Gcm::new(&key.into());
    
    let nonce = Aes256Gcm::generate_nonce(&mut AesOsRng);
    let ciphertext = cipher
        .encrypt(&nonce, password.as_bytes())
        .map_err(|e| CryptoError::EncryptionError(e.to_string()))?;
    
    Ok(EncryptedData {
        ciphertext: general_purpose::STANDARD.encode(&ciphertext),
        nonce: general_purpose::STANDARD.encode(nonce.as_slice()),
        salt: general_purpose::STANDARD.encode(&salt),
    })
}

pub fn decrypt_password(
    master_password: &str,
    encrypted: &EncryptedData,
) -> Result<String, CryptoError> {
    let salt = general_purpose::STANDARD
        .decode(&encrypted.salt)
        .map_err(|e| CryptoError::InvalidFormat(e.to_string()))?;
    
    let nonce_bytes = general_purpose::STANDARD
        .decode(&encrypted.nonce)
        .map_err(|e| CryptoError::InvalidFormat(e.to_string()))?;
    
    let ciphertext = general_purpose::STANDARD
        .decode(&encrypted.ciphertext)
        .map_err(|e| CryptoError::InvalidFormat(e.to_string()))?;
    
    let key = derive_key(master_password, &salt)?;
    let cipher = Aes256Gcm::new(&key.into());
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    let plaintext = cipher
        .decrypt(nonce, ciphertext.as_ref())
        .map_err(|e| CryptoError::DecryptionError(e.to_string()))?;
    
    String::from_utf8(plaintext)
        .map_err(|e| CryptoError::DecryptionError(e.to_string()))
}

pub fn generate_salt() -> String {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    general_purpose::STANDARD.encode(&salt)
}

pub fn hash_master_password(master_password: &str) -> Result<(String, String), CryptoError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    
    let password_hash = argon2
        .hash_password(master_password.as_bytes(), &salt)
        .map_err(|e| CryptoError::KeyDerivationError(e.to_string()))?;
    
    Ok((password_hash.to_string(), salt.to_string()))
}
