use cp_lock::{Keybag, IDLE_MINUTES};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, Runtime};

pub struct Vault(pub Mutex<bool>);

impl Default for Vault {
    fn default() -> Self {
        Self(Mutex::new(false))
    }
}

/// Keeps the OS session-lock listener alive for the settings process.
pub struct SessionWatch(pub Mutex<Option<SessionListening>>);

impl Default for SessionWatch {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

#[cfg(target_os = "windows")]
pub type SessionListening = cp_win_sys::session::Listening;

#[cfg(target_os = "macos")]
pub type SessionListening = cp_mac_sys::session::Listening;

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub type SessionListening = ();

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub enabled: bool,
    pub unlocked: bool,
    pub idle_minutes: u16,
}

fn bag_path() -> Result<std::path::PathBuf, String> {
    let dir = crate::settings::folder().ok_or_else(crate::settings::nowhere)?;
    Ok(cp_lock::at(&dir))
}

fn data_dir() -> Result<std::path::PathBuf, String> {
    crate::settings::folder().ok_or_else(crate::settings::nowhere)
}

fn remember<R: Runtime>(app: &AppHandle<R>, on: bool) {
    if let Some(vault) = app.try_state::<Vault>()
        && let Ok(mut held) = vault.0.lock()
    {
        *held = on;
    }
}

fn session_locked() -> bool {
    #[cfg(target_os = "windows")]
    {
        return cp_win_sys::session::locked();
    }
    #[cfg(target_os = "macos")]
    {
        return cp_mac_sys::session::locked();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        false
    }
}

fn on_session_lock(heard: impl Fn() + Send + Sync + 'static) -> Option<SessionListening> {
    #[cfg(target_os = "windows")]
    {
        return cp_win_sys::session::listen(heard);
    }
    #[cfg(target_os = "macos")]
    {
        return cp_mac_sys::session::listen(heard);
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = heard;
        None
    }
}

/// Seal the whole app (panel + settings): mark sealed and notify the UI.
pub fn seal_now<R: Runtime>(app: &AppHandle<R>) {
    remember(app, false);
    if let Some(dir) = crate::settings::folder() {
        if cp_lock::try_read(&cp_lock::at(&dir)).ok().flatten().is_none() {
            return;
        }
        cp_lock::mark_sealed(&dir);
    }
    let _ = app.emit("lock-sealed", ());
    crate::tray::refresh_lock(app);
}

/// Forget the settings unlock and tear the one-shot panel session when the OS locks.
pub fn seal_for_os_lock<R: Runtime>(app: &AppHandle<R>) {
    seal_now(app);
}

/// Start listening for workstation / screen lock in the settings process.
pub fn watch_os_lock<R: Runtime>(app: &AppHandle<R>) {
    let handle = app.clone();
    let listening = on_session_lock(move || {
        seal_for_os_lock(&handle);
    });
    if let Some(state) = app.try_state::<SessionWatch>()
        && let Ok(mut held) = state.0.lock()
    {
        *held = listening;
    }
}

/// Whether settings/panel may treat the lock as open (unit-tested).
/// `lock.sealed` is the whole-app lock bit when a keybag exists.
#[must_use]
pub fn status_unlocked(has_bag: bool, sealed: bool) -> bool {
    !has_bag || !sealed
}

fn sealed_now() -> bool {
    crate::settings::folder().is_some_and(|dir| cp_lock::is_sealed(&dir))
}

fn require_open<R: Runtime>(_app: &AppHandle<R>) -> Result<(), String> {
    let path = bag_path()?;
    let has_bag = cp_lock::try_read(&path).map_err(said)?.is_some();
    if status_unlocked(has_bag, sealed_now()) {
        Ok(())
    } else {
        Err("lock-need-unlock".into())
    }
}

#[tauri::command]
pub fn lock_status(app: AppHandle) -> Result<Status, String> {
    let path = bag_path()?;
    let bag = cp_lock::try_read(&path).map_err(said)?;
    crate::tray::refresh_lock(&app);
    Ok(Status {
        enabled: bag.is_some(),
        unlocked: status_unlocked(bag.is_some(), sealed_now()),
        idle_minutes: bag
            .as_ref()
            .map(|one| one.idle_minutes)
            .unwrap_or(IDLE_MINUTES),
    })
}

#[tauri::command]
pub fn lock_enable(
    app: AppHandle,
    unlock: String,
    recovery: String,
    idle_minutes: u16,
) -> Result<Status, String> {
    let path = bag_path()?;
    if cp_lock::try_read(&path).map_err(said)?.is_some() {
        return Err("lock-already".into());
    }
    let bag = Keybag::create(&unlock, &recovery, idle_minutes).map_err(said)?;
    cp_lock::write(&path, &bag).map_err(said)?;
    remember(&app, true);
    let dir = data_dir()?;
    cp_lock::clear_sealed(&dir);
    let _ = cp_lock::leave_session(&dir);
    let _ = crate::panel::relight(&app);
    lock_status(app)
}

#[tauri::command]
pub fn lock_disable(app: AppHandle, password: String) -> Result<Status, String> {
    let path = bag_path()?;
    let bag = cp_lock::read(&path).map_err(said)?;
    bag.either_ok(&password).map_err(said)?;
    cp_lock::remove(&path).map_err(said)?;
    if let Ok(dir) = data_dir() {
        cp_lock::clear_session(&dir);
        cp_lock::clear_sealed(&dir);
    }
    remember(&app, false);
    let _ = crate::panel::relight(&app);
    lock_status(app)
}

#[tauri::command]
pub fn lock_unlock(app: AppHandle, password: String) -> Result<Status, String> {
    let path = bag_path()?;
    let bag = cp_lock::read(&path).map_err(said)?;
    bag.either_ok(&password).map_err(said)?;
    remember(&app, true);
    let dir = data_dir()?;
    cp_lock::clear_sealed(&dir);
    let _ = cp_lock::leave_session(&dir);
    let _ = crate::panel::relight(&app);
    lock_status(app)
}

#[tauri::command]
pub fn lock_change_unlock(
    app: AppHandle,
    password: String,
    new_unlock: String,
) -> Result<Status, String> {
    require_open(&app)?;
    let path = bag_path()?;
    let mut bag = cp_lock::read(&path).map_err(said)?;
    bag.change_unlock(&password, &new_unlock).map_err(said)?;
    cp_lock::write(&path, &bag).map_err(said)?;
    remember(&app, true);
    lock_status(app)
}

#[tauri::command]
pub fn lock_change_recovery(
    app: AppHandle,
    password: String,
    new_recovery: String,
) -> Result<Status, String> {
    require_open(&app)?;
    let path = bag_path()?;
    let mut bag = cp_lock::read(&path).map_err(said)?;
    bag.change_recovery(&password, &new_recovery).map_err(said)?;
    cp_lock::write(&path, &bag).map_err(said)?;
    remember(&app, true);
    lock_status(app)
}

#[tauri::command]
pub fn lock_idle(app: AppHandle, idle_minutes: u16) -> Result<Status, String> {
    require_open(&app)?;
    let path = bag_path()?;
    let mut bag = cp_lock::read(&path).map_err(said)?;
    bag.idle_minutes = if idle_minutes == 0 {
        IDLE_MINUTES
    } else {
        idle_minutes
    };
    cp_lock::write(&path, &bag.sane()).map_err(said)?;
    lock_status(app)
}

/// Lock now from the tray (no password).
#[tauri::command]
pub fn lock_seal(app: AppHandle) -> Result<Status, String> {
    let path = bag_path()?;
    if cp_lock::try_read(&path).map_err(said)?.is_none() {
        return lock_status(app);
    }
    seal_now(&app);
    lock_status(app)
}

/// Whether a one-shot panel session may be left (unit-tested).
#[must_use]
pub fn may_leave_session(os_locked: bool, sealed: bool) -> bool {
    !os_locked && !sealed
}

/// Leave a one-shot session for the panel when it is (re)spawned unlocked.
pub fn leave_session_for_panel<R: Runtime>(app: &AppHandle<R>) {
    let _ = app;
    let sealed = crate::settings::folder().is_some_and(|dir| cp_lock::is_sealed(&dir));
    if !may_leave_session(session_locked(), sealed) {
        return;
    }
    if let Some(dir) = crate::settings::folder() {
        let _ = cp_lock::leave_session(&dir);
    }
}

fn said(why: cp_lock::Error) -> String {
    match why {
        cp_lock::Error::BadPassword => "lock-bad-password".into(),
        cp_lock::Error::SamePasswords => "lock-same-passwords".into(),
        cp_lock::Error::EmptyPassword => "lock-empty-password".into(),
        cp_lock::Error::Damaged | cp_lock::Error::Malformed(_) => "lock-damaged".into(),
        cp_lock::Error::File(_) | cp_lock::Error::Unwritable(_) => "lock-file".into(),
    }
}

#[cfg(test)]
#[path = "lock_test.rs"]
mod tests;
