use super::*;

#[test]
fn a_sidecar_starts_with_nobody_on_the_other_end() {
    let sidecar = Sidecar::default();
    assert!(sidecar.0.lock().expect("unpoisoned").is_none());
}

#[test]
fn this_process_counts_as_still_alive() {
    assert!(pid_alive(std::process::id()));
}

#[test]
fn a_zero_pid_does_not_count_as_alive() {
    assert!(!pid_alive(0));
}
