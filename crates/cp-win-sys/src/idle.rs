use std::mem::size_of;
use std::time::Duration;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

/// How long since the last keyboard or mouse input on this session.
///
/// `None` if Windows would not say. Tick counts wrap; a wrap still yields a
/// short age, which means "still active" for panel re-lock purposes.
pub fn input_idle() -> Option<Duration> {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        return None;
    }
    let elapsed = unsafe { GetTickCount() }.wrapping_sub(info.dwTime);
    Some(Duration::from_millis(u64::from(elapsed)))
}

#[cfg(test)]
#[path = "idle_test.rs"]
mod tests;
