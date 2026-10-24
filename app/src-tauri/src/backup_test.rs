use crate::backup::history_looks_locked;
use crate::settings::history;

#[test]
fn a_locked_or_busy_history_is_retried_instead_of_given_up_at_once() {
    assert!(history_looks_locked("database is locked"));
    assert!(history_looks_locked("the history stayed busy"));
    assert!(history_looks_locked("the database: disk I/O error"));
    assert!(!history_looks_locked("the file is not a CoPanda backup"));
}

#[test]
fn the_history_a_backup_speaks_for_is_the_one_the_panel_writes() {
    let Ok(db) = history() else {
        return;
    };
    let dir = crate::settings::folder().expect("a folder");
    assert!(db.starts_with(&dir));
    assert_eq!(
        db.file_name().and_then(|it| it.to_str()),
        Some("history.db")
    );
}
