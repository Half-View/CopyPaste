use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, MAP_VIRTUAL_KEY_TYPE,
    MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};

pub const OURS: usize = 0x0C0B_9A57;

/// After Ctrl is down, wait before V so Electron sees the modifier.
/// Must NOT sit between a lone Alt KEYUP and Ctrl — that opens menu mode.
pub const CTRL_SETTLES: Duration = Duration::from_millis(16);

const VK_V: VIRTUAL_KEY = VIRTUAL_KEY(b'V' as u16);

const VK_UNASSIGNED: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

pub fn mask_batch() -> Vec<INPUT> {
    vec![key(VK_UNASSIGNED, false), key(VK_UNASSIGNED, true)]
}

pub fn mask_menu() -> bool {
    if ![VK_MENU, VK_LWIN, VK_RWIN].into_iter().any(pressed) {
        return true;
    }
    send(&mask_batch())
}

/// Lift stray modifiers and press Ctrl in one SendInput.
pub fn arm_batch() -> Vec<INPUT> {
    let mut batch = Vec::with_capacity(6);
    for held in [VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_CONTROL] {
        batch.push(key(held, true));
    }
    batch.push(key(VK_CONTROL, false));
    batch
}

/// V while Ctrl is already down, then release Ctrl.
pub fn strike_batch() -> Vec<INPUT> {
    vec![
        key(VK_V, false),
        key(VK_V, true),
        key(VK_CONTROL, true),
    ]
}

pub fn lift_control() -> bool {
    send(&[key(VK_CONTROL, true)])
}

/// Full shape for tests: arm then strike.
pub fn paste_batch() -> Vec<INPUT> {
    let mut batch = arm_batch();
    batch.extend(strike_batch());
    batch
}

pub fn paste() -> bool {
    if !send(&arm_batch()) {
        return false;
    }
    std::thread::sleep(CTRL_SETTLES);
    if send(&strike_batch()) {
        return true;
    }
    let _ = lift_control();
    false
}

fn key(code: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }

    let scan = unsafe { MapVirtualKeyW(u32::from(code.0), MAP_VIRTUAL_KEY_TYPE(0)) } as u16;
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                wVk: code,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OURS,
            },
        },
    }
}

pub fn send(batch: &[INPUT]) -> bool {
    let sent = unsafe { SendInput(batch, std::mem::size_of::<INPUT>() as i32) };
    sent as usize == batch.len()
}

pub fn modifiers_still_held() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(pressed)
}

fn pressed(code: VIRTUAL_KEY) -> bool {
    let state =
        unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(i32::from(code.0)) };
    state as u16 & 0x8000 != 0
}

#[cfg(test)]
#[path = "keystroke_test.rs"]
mod tests;
