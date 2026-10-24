use super::*;

#[test]
fn the_session_knows_how_long_since_the_last_input() {
    let age = input_idle().expect("Windows should know the last input age");
    assert!(age < Duration::from_secs(24 * 60 * 60), "{age:?}");
}

#[test]
fn asking_twice_in_a_row_stays_near_the_same_age() {
    let first = input_idle().expect("first");
    let second = input_idle().expect("second");
    let gap = first.abs_diff(second);
    assert!(gap < Duration::from_secs(2), "{first:?} vs {second:?}");
}
