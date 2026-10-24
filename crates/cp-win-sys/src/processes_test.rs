use super::alive;

#[test]
fn this_process_is_alive() {
    assert!(alive(std::process::id()));
}

#[test]
fn a_zero_pid_is_not_alive() {
    assert!(!alive(0));
}
