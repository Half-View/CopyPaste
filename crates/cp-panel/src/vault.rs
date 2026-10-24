//! Panel lock gate: unlock / recovery password before the main UI.

use cp_lock::Keybag;
use slint::ComponentHandle;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// How the panel should start after looking at the keybag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    /// 0 = lock off.
    pub idle_minutes: u16,
    /// True when the UI must show the unlock overlay (serve keeps watching).
    pub locked: bool,
}

/// Prepare the lock gate.
///
/// In `--serve` mode a missing session means start locked without blocking the
/// process, so clipboard watching still runs. Outside serve, the unlock window
/// is shown and cancelling refuses to start.
pub fn prepare(data_dir: &Path, serve: bool) -> Result<Gate, String> {
    let path = cp_lock::at(data_dir);
    let Some(bag) = cp_lock::try_read(&path).map_err(|why| why.to_string())? else {
        return Ok(Gate {
            idle_minutes: 0,
            locked: false,
        });
    };
    if cp_lock::take_session(data_dir) {
        cp_lock::clear_sealed(data_dir);
        return Ok(Gate {
            idle_minutes: bag.idle_minutes,
            locked: false,
        });
    }
    if serve {
        cp_lock::mark_sealed(data_dir);
        return Ok(Gate {
            idle_minutes: bag.idle_minutes,
            locked: true,
        });
    }
    ask(&bag, data_dir)?;
    if cp_lock::try_read(&path)
        .map_err(|why| why.to_string())?
        .is_none()
    {
        return Ok(Gate {
            idle_minutes: 0,
            locked: false,
        });
    }
    cp_lock::clear_sealed(data_dir);
    Ok(Gate {
        idle_minutes: bag.idle_minutes,
        locked: false,
    })
}

fn ask(bag: &Keybag, data_dir: &Path) -> Result<(), String> {
    let window = crate::Unlock::new().map_err(|why| why.to_string())?;
    let kept = crate::kept::read();
    crate::say::adopt(kept.tongue);
    crate::app::dress_theme(window.global::<crate::Theme>(), kept);
    dress_window(&window);

    let outcome: Arc<Mutex<Option<Result<(), ()>>>> = Arc::new(Mutex::new(None));
    let dir = data_dir.to_path_buf();
    {
        let outcome = outcome.clone();
        let weak = window.as_weak();
        let bag = bag.clone();
        window.on_submitted(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if ui.get_busy() {
                return;
            }
            let password = ui.get_secret().to_string();
            ui.set_busy(true);
            ui.set_trouble(Default::default());
            let outcome = outcome.clone();
            let weak = weak.clone();
            let bag = bag.clone();
            std::thread::spawn(move || {
                let ok = bag.either_ok(&password);
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_busy(false);
                    match ok {
                        Ok(()) => {
                            if let Ok(mut held) = outcome.lock() {
                                *held = Some(Ok(()));
                            }
                            let _ = ui.hide();
                            let _ = slint::quit_event_loop();
                        }
                        Err(_) => {
                            ui.set_trouble(bad().into());
                            ui.set_secret(String::new().into());
                        }
                    }
                });
            });
        });
    }
    {
        let outcome = outcome.clone();
        let weak = window.as_weak();
        let dir = dir.clone();
        window.on_turned_off(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if ui.get_busy() {
                return;
            }
            let password = ui.get_secret().to_string();
            ui.set_busy(true);
            ui.set_trouble(Default::default());
            let outcome = outcome.clone();
            let weak = weak.clone();
            let dir = dir.clone();
            std::thread::spawn(move || {
                let ok = turn_off(&dir, &password);
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_busy(false);
                    match ok {
                        Ok(()) => {
                            if let Ok(mut held) = outcome.lock() {
                                *held = Some(Ok(()));
                            }
                            let _ = ui.hide();
                            let _ = slint::quit_event_loop();
                        }
                        Err(_) => {
                            ui.set_trouble(bad().into());
                            ui.set_secret(String::new().into());
                        }
                    }
                });
            });
        });
    }
    {
        let outcome = outcome.clone();
        let weak = window.as_weak();
        window.on_cancelled(move || {
            if let Some(ui) = weak.upgrade() {
                if ui.get_busy() {
                    return;
                }
                let _ = ui.hide();
            }
            if let Ok(mut held) = outcome.lock() {
                *held = Some(Err(()));
            }
            let _ = slint::quit_event_loop();
        });
    }

    window.show().map_err(|why| why.to_string())?;
    slint::run_event_loop().map_err(|why| why.to_string())?;
    match outcome.lock().ok().and_then(|mut held| held.take()) {
        Some(Ok(())) => Ok(()),
        _ => Err("unlock cancelled".into()),
    }
}

pub fn dress_words(words: &crate::Words<'_>) {
    words.set_unlock_title(crate::say::pick("Desbloquear", "Unlock", "解锁").into());
    words.set_unlock_why(
        crate::say::pick(
            "Contraseña de desbloqueo o de recuperación",
            "Unlock or recovery password",
            "解锁密码或恢复密码",
        )
        .into(),
    );
    words.set_unlock_go(crate::say::pick("Abrir", "Unlock", "解锁").into());
    words.set_unlock_cancel(crate::say::pick("Ocultar", "Hide", "隐藏").into());
    words.set_unlock_forgot(
        crate::say::pick(
            "¿Olvidaste la de desbloqueo?",
            "Forgot the unlock password?",
            "忘记了解锁密码？",
        )
        .into(),
    );
    words.set_unlock_forgot_why(
        crate::say::pick(
            "Escribe la de recuperación arriba y cierra el bloqueo, o desbloquea con ella.",
            "Enter the recovery password above, then turn the lock off — or unlock with it.",
            "在上方输入恢复密码后可关闭锁定，或直接用它解锁。",
        )
        .into(),
    );
    words.set_unlock_turn_off(
        crate::say::pick("Quitar el bloqueo", "Turn off the lock", "关闭锁定").into(),
    );
    words.set_unlock_bad(bad().into());
    words.set_unlock_wait(crate::say::pick("Un momento…", "One moment…", "请稍候…").into());
}

fn dress_window(window: &crate::Unlock) {
    let words = window.global::<crate::Words>();
    dress_words(&words);
    words.set_unlock_cancel(crate::say::pick("Salir", "Quit", "退出").into());
}

fn bad() -> &'static str {
    crate::say::pick(
        "Esa contraseña no es correcta.",
        "That password is not correct.",
        "密码不正确",
    )
}

pub fn verify(data_dir: &Path, password: &str) -> Result<(), String> {
    let bag = cp_lock::read(&cp_lock::at(data_dir)).map_err(|why| why.to_string())?;
    bag.either_ok(password).map_err(|why| why.to_string())
}

/// Turn the lock off after the unlock or recovery password is accepted.
pub fn turn_off(data_dir: &Path, password: &str) -> Result<(), String> {
    let path = cp_lock::at(data_dir);
    let bag = cp_lock::read(&path).map_err(|why| why.to_string())?;
    bag.either_ok(password).map_err(|why| why.to_string())?;
    cp_lock::remove(&path).map_err(|why| why.to_string())?;
    cp_lock::clear_session(data_dir);
    cp_lock::clear_sealed(data_dir);
    Ok(())
}
