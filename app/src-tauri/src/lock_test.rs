use super::{may_leave_session, status_unlocked};

#[test]
fn a_session_is_left_when_unsealed_and_the_os_is_open() {
    assert!(may_leave_session(false, false));
}

#[test]
fn an_os_lock_blocks_leaving_a_session() {
    assert!(!may_leave_session(true, false));
}

#[test]
fn a_seal_blocks_leaving_a_session() {
    assert!(!may_leave_session(false, true));
}

#[test]
fn status_is_open_without_a_bag() {
    assert!(status_unlocked(false, false));
    assert!(status_unlocked(false, true));
}

#[test]
fn status_stays_closed_while_sealed() {
    assert!(!status_unlocked(true, true));
}

#[test]
fn status_opens_when_unsealed() {
    assert!(status_unlocked(true, false));
}
