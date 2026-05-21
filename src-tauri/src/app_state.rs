use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroize;

#[derive(Clone, Debug)]
pub struct SecureString {
    inner: Vec<u8>,
}

impl SecureString {
    pub fn new(s: &str) -> Self {
        Self {
            inner: s.as_bytes().to_vec(),
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.inner).ok()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.zeroize();
        self.inner.clear();
    }
}

impl Drop for SecureString {
    fn drop(&mut self) {
        self.clear();
    }
}

impl PartialEq for SecureString {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

#[derive(PartialEq, Clone, Debug)]
pub enum AppLockState {
    Unlocked,
    Locked,
    NeedsSetup,
}

pub struct AppState {
    master_password: Mutex<Option<SecureString>>,
    lock_state: Mutex<AppLockState>,
    last_activity: Mutex<u64>,
    auto_lock_timeout: Mutex<u64>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            master_password: Mutex::new(None),
            lock_state: Mutex::new(AppLockState::NeedsSetup),
            last_activity: Mutex::new(Self::current_time()),
            auto_lock_timeout: Mutex::new(300),
        }
    }

    fn current_time() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    pub fn set_master_password(&self, password: &str) {
        let mut guard = self.master_password.lock().unwrap();
        *guard = Some(SecureString::new(password));
        self.update_activity();
        self.set_lock_state(AppLockState::Unlocked);
    }

    pub fn get_master_password(&self) -> Option<String> {
        let guard = self.master_password.lock().unwrap();
        guard.as_ref().and_then(|s| s.as_str().map(|s| s.to_string()))
    }

    pub fn clear_master_password(&self) {
        let mut guard = self.master_password.lock().unwrap();
        if let Some(ref mut s) = *guard {
            s.clear();
        }
        *guard = None;
    }

    pub fn get_lock_state(&self) -> AppLockState {
        self.lock_state.lock().unwrap().clone()
    }

    pub fn set_lock_state(&self, state: AppLockState) {
        let mut guard = self.lock_state.lock().unwrap();
        *guard = state;
    }

    pub fn update_activity(&self) {
        let mut guard = self.last_activity.lock().unwrap();
        *guard = Self::current_time();
    }

    pub fn set_auto_lock_timeout(&self, seconds: u64) {
        let mut guard = self.auto_lock_timeout.lock().unwrap();
        *guard = seconds;
    }

    pub fn should_auto_lock(&self) -> bool {
        let state = self.get_lock_state();
        if state != AppLockState::Unlocked {
            return false;
        }

        let last = self.last_activity.lock().unwrap().clone();
        let timeout = self.auto_lock_timeout.lock().unwrap().clone();
        let current = Self::current_time();

        current.saturating_sub(last) > timeout
    }

    pub fn lock(&self) {
        self.clear_master_password();
        self.set_lock_state(AppLockState::Locked);
    }

    pub fn is_unlocked(&self) -> bool {
        self.get_lock_state() == AppLockState::Unlocked
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
