use std::time::Duration;

unsafe extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
}

const COMBINED_SESSION: i32 = 0;
/// `kCGAnyInputEventType` — any keyboard or mouse event.
const ANY_INPUT: u32 = u32::MAX;

/// How long since the last keyboard or mouse input on this session.
///
/// `None` if Core Graphics would not say (non-finite or negative age).
pub fn input_idle() -> Option<Duration> {
    let secs = unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION, ANY_INPUT) };
    Duration::try_from_secs_f64(secs).ok()
}

#[cfg(test)]
#[path = "idle_test.rs"]
mod tests;
