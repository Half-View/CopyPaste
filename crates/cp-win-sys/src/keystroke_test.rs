use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_SCANCODE;

fn ups(batch: &[INPUT]) -> Vec<bool> {
    batch
        .iter()
        .map(|one| unsafe { one.Anonymous.ki.dwFlags }.contains(KEYEVENTF_KEYUP))
        .collect()
}

fn codes(batch: &[INPUT]) -> Vec<u16> {
    batch
        .iter()
        .map(|one| unsafe { one.Anonymous.ki.wVk }.0)
        .collect()
}

#[test]
fn arm_lifts_modifiers_and_holds_control() {
    let batch = arm_batch();
    assert_eq!(batch.len(), 6);
    assert_eq!(ups(&batch)[..5], [true; 5]);
    assert!(!ups(&batch)[5], "control stays down for the strike");
    assert_eq!(codes(&batch)[5], VK_CONTROL.0);
}

#[test]
fn strike_is_v_then_control_up() {
    let batch = strike_batch();
    assert_eq!(ups(&batch), [false, true, true]);
    assert_eq!(
        codes(&batch),
        [VK_V.0, VK_V.0, VK_CONTROL.0],
        "V only after arm already pressed Ctrl"
    );
}

#[test]
fn arm_keeps_alt_release_with_control_down() {
    let batch = arm_batch();
    let codes = codes(&batch);
    let alt = codes
        .iter()
        .position(|code| *code == VK_MENU.0)
        .expect("alt");
    let control_down = codes.len() - 1;
    assert!(
        alt < control_down,
        "Alt KEYUP must share the SendInput with Ctrl down or Windows opens the menu"
    );
}

#[test]
fn the_windows_key_is_released_in_arm_before_strike() {
    let arm = codes(&arm_batch());
    assert!(arm.contains(&VK_LWIN.0) && arm.contains(&VK_RWIN.0));
    assert!(
        !codes(&strike_batch()).contains(&VK_LWIN.0),
        "win stays out of the V SendInput"
    );
}

#[test]
fn paste_shape_is_arm_then_strike() {
    let batch = paste_batch();
    assert_eq!(batch.len(), arm_batch().len() + strike_batch().len());
    let ups = ups(&batch);
    assert_eq!(ups[..5], [true; 5]);
    assert_eq!(ups[5..], [false, false, true, true]);
}

#[test]
fn control_is_down_before_v() {
    let events: Vec<(u16, bool)> = paste_batch()
        .iter()
        .map(|one| {
            let ki = unsafe { one.Anonymous.ki };
            (ki.wVk.0, ki.dwFlags.contains(KEYEVENTF_KEYUP))
        })
        .collect();
    let control_down = events
        .iter()
        .position(|(code, up)| *code == VK_CONTROL.0 && !*up)
        .expect("ctrl down");
    let v_down = events
        .iter()
        .position(|(code, up)| *code == VK_V.0 && !*up)
        .expect("v down");
    assert!(control_down < v_down);
}

#[test]
fn the_control_that_presses_is_not_the_one_that_releases() {
    let control: Vec<bool> = paste_batch()
        .iter()
        .filter(|one| unsafe { one.Anonymous.ki.wVk } == VK_CONTROL)
        .map(|one| unsafe { one.Anonymous.ki.dwFlags }.contains(KEYEVENTF_KEYUP))
        .collect();
    assert_eq!(control, [true, false, true]);
}

#[test]
fn arm_and_strike_each_stay_one_send() {
    assert_eq!(arm_batch().len(), 6);
    assert_eq!(
        strike_batch().len(),
        3,
        "do not interleave another injector between V down and Ctrl up"
    );
}

#[test]
fn the_gap_is_after_control_not_after_bare_alt() {
    assert!(CTRL_SETTLES >= Duration::from_millis(9));
    assert!(CTRL_SETTLES < Duration::from_millis(50));
}

#[test]
fn every_event_carries_a_scan_code() {
    for one in paste_batch() {
        assert_ne!(unsafe { one.Anonymous.ki.wScan }, 0);
    }
}

#[test]
fn every_event_is_marked_as_ours() {
    for one in paste_batch() {
        assert_eq!(unsafe { one.Anonymous.ki.dwExtraInfo }, OURS);
    }
}

#[test]
fn nothing_is_flagged_as_a_bare_scan_code() {
    for one in paste_batch() {
        let flags = unsafe { one.Anonymous.ki.dwFlags };
        assert!(!flags.contains(KEYEVENTF_SCANCODE));
    }
}

#[test]
fn the_mask_is_one_tap_of_a_key_no_app_answers_to() {
    let batch = mask_batch();
    let taps: Vec<(u16, bool)> = batch
        .iter()
        .map(|one| {
            let ki = unsafe { one.Anonymous.ki };
            (ki.wVk.0, ki.dwFlags.contains(KEYEVENTF_KEYUP))
        })
        .collect();
    assert_eq!(taps, [(0xE8, false), (0xE8, true)]);
}

#[test]
fn with_no_alt_or_windows_key_held_there_is_no_menu_to_keep_closed() {
    if [VK_MENU, VK_LWIN, VK_RWIN].into_iter().any(pressed) {
        return;
    }
    assert!(mask_menu());
}
