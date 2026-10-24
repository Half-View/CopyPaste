use super::*;
use tempfile::tempdir;

#[test]
fn either_password_opens_a_fresh_bag() {
    let bag = Keybag::create("unlock-one", "recover-one", 15).expect("created");
    bag.unlock_ok("unlock-one").expect("unlock");
    bag.recovery_ok("recover-one").expect("recover");
    assert!(matches!(bag.unlock_ok("nope"), Err(Error::BadPassword)));
}

#[test]
fn the_two_passwords_have_to_differ() {
    assert!(matches!(
        Keybag::create("same", "same", 15),
        Err(Error::SamePasswords)
    ));
}

#[test]
fn changing_unlock_keeps_recovery() {
    let mut bag = Keybag::create("old-unlock", "recover-one", 15).expect("created");
    bag.change_unlock("recover-one", "new-unlock")
        .expect("changed");
    bag.unlock_ok("new-unlock").expect("unlock");
    assert!(matches!(
        bag.unlock_ok("old-unlock"),
        Err(Error::BadPassword)
    ));
    bag.recovery_ok("recover-one").expect("recover");
}

#[test]
fn a_bag_round_trips_through_the_file() {
    let dir = tempdir().expect("dir");
    let path = at(dir.path());
    let bag = Keybag::create("unlock-one", "recover-one", 30).expect("created");
    write(&path, &bag).expect("written");
    let back = read(&path).expect("read");
    assert_eq!(back.idle_minutes, 30);
    back.unlock_ok("unlock-one").expect("unlock");
}

#[test]
fn a_session_is_one_shot() {
    let dir = tempdir().expect("dir");
    leave_session(dir.path()).expect("left");
    assert!(take_session(dir.path()));
    assert!(!take_session(dir.path()));
}

#[test]
fn clearing_a_session_removes_the_file() {
    let dir = tempdir().expect("dir");
    leave_session(dir.path()).expect("left");
    clear_session(dir.path());
    assert!(!take_session(dir.path()));
    clear_session(dir.path());
}

#[test]
fn a_seal_blocks_leaving_and_taking_a_session() {
    let dir = tempdir().expect("dir");
    leave_session(dir.path()).expect("left");
    mark_sealed(dir.path());
    assert!(is_sealed(dir.path()));
    leave_session(dir.path()).expect("refused while sealed");
    assert!(!session_at(dir.path()).is_file());
    assert!(!take_session(dir.path()));
    clear_sealed(dir.path());
    leave_session(dir.path()).expect("left");
    assert!(take_session(dir.path()));
}

#[test]
fn empty_passwords_are_refused() {
    assert!(matches!(
        Keybag::create("", "recover-one", 15),
        Err(Error::EmptyPassword)
    ));
}

#[test]
fn zero_idle_becomes_the_default() {
    let bag = Keybag::create("unlock-one", "recover-one", 0)
        .expect("created")
        .sane();
    assert_eq!(bag.idle_minutes, IDLE_MINUTES);
}

#[test]
fn a_missing_bag_is_none_not_an_error() {
    let dir = tempdir().expect("dir");
    assert!(try_read(&at(dir.path())).expect("read").is_none());
}

#[test]
fn changing_recovery_keeps_unlock() {
    let mut bag = Keybag::create("unlock-one", "old-recover", 15).expect("created");
    bag.change_recovery("unlock-one", "new-recover")
        .expect("changed");
    bag.unlock_ok("unlock-one").expect("unlock");
    bag.recovery_ok("new-recover").expect("recover");
    assert!(matches!(
        bag.recovery_ok("old-recover"),
        Err(Error::BadPassword)
    ));
}
