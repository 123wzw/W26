use crate::app_state::{AppState, AppLockState};
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};

pub fn handle_app_event(app: &AppHandle, event: &RunEvent) {
    match event {
        RunEvent::WindowEvent {
            label: _,
            event,
            ..
        } => match event {
            WindowEvent::Focused(true) => {
                check_auto_lock(app);
            }
            WindowEvent::Focused(false) => {
                let state = app.state::<AppState>();
                state.update_activity();
            }
            WindowEvent::CloseRequested { .. } => {
                let state = app.state::<AppState>();
                state.lock();
            }
            _ => {}
        },
        RunEvent::Resumed => {
            handle_resume(app);
        }
        RunEvent::Suspended => {
            handle_suspend(app);
        }
        RunEvent::ExitRequested { .. } => {
            let state = app.state::<AppState>();
            state.lock();
        }
        _ => {}
    }
}

fn handle_resume(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.is_unlocked() {
        state.lock();
        emit_lock_state_changed(app, AppLockState::Locked);
    }
}

fn handle_suspend(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.is_unlocked() {
        state.lock();
    }
}

fn check_auto_lock(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.should_auto_lock() {
        state.lock();
        emit_lock_state_changed(app, AppLockState::Locked);
    }
}

pub fn emit_lock_state_changed(app: &AppHandle, state: AppLockState) {
    let state_str = match state {
        AppLockState::Unlocked => "unlocked",
        AppLockState::Locked => "locked",
        AppLockState::NeedsSetup => "needs_setup",
    };
    
    let _ = app.emit_all("lock-state-changed", state_str);
}
