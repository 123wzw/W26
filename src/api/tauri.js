import { invoke } from '@tauri-apps/api/tauri'
import { listen } from '@tauri-apps/api/event'

export async function initDatabase() {
  return invoke('init_database')
}

export async function setMasterPassword(password) {
  return invoke('set_master_password', { masterPassword: password })
}

export async function verifyMasterPassword(password) {
  return invoke('verify_master_password', { masterPassword: password })
}

export async function unlockWithPassword(password) {
  return invoke('unlock_with_password', { masterPassword: password })
}

export async function lockApp() {
  return invoke('lock_app')
}

export async function getLockState() {
  return invoke('get_lock_state')
}

export async function setAutoLockTimeout(seconds) {
  return invoke('set_auto_lock_timeout', { seconds })
}

export async function addPassword(website, username, password) {
  return invoke('add_password', {
    request: {
      website,
      username,
      password,
      masterPassword: null,
    },
  })
}

export async function getPasswords() {
  return invoke('get_passwords')
}

export async function deletePassword(id) {
  return invoke('delete_password', { id })
}

export async function decryptPassword(encrypted) {
  return invoke('decrypt_password', {
    request: {
      encrypted,
      masterPassword: null,
    },
  })
}

export function onLockStateChanged(callback) {
  return listen('lock-state-changed', (event) => {
    callback(event.payload)
  })
}

export async function checkPasswordHealth() {
  return invoke('check_password_health')
}
