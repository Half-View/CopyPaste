use super::*;
use crate::model::{Metrics, Rows};
use std::time::Duration;

#[test]
fn idle_prefers_system_age_when_the_os_knows() {
    assert_eq!(
        idle_for(Some(Duration::from_secs(30)), Duration::from_secs(900)),
        Duration::from_secs(30)
    );
}

#[test]
fn idle_falls_back_to_panel_touch_when_the_os_is_silent() {
    assert_eq!(
        idle_for(None, Duration::from_secs(120)),
        Duration::from_secs(120)
    );
}

#[test]
fn computer_activity_keeps_the_panel_from_re_locking() {
    let limit = Duration::from_secs(15 * 60);
    let age = idle_for(Some(Duration::from_secs(10)), Duration::from_secs(20 * 60));
    assert!(age < limit);
}

#[test]
fn a_quiet_computer_past_the_limit_re_locks() {
    let limit = Duration::from_secs(15 * 60);
    let age = idle_for(Some(Duration::from_secs(20 * 60)), Duration::from_secs(5));
    assert!(age >= limit);
}

const SIZES: Metrics = Metrics {
    body_json: 59.0,
    body_link: 36.0,
    body_folder: 36.0,
    body_papers: 40.0,
    body_media: 36.0,
    head: 23.0,
    tall: 146.0,
    json: 112.0,
    plain: 86.0,
    mixed: 60.0,
    found: 68.0,
    frame: 50.0,
    line: 18.0,
    shut_lines: 2,
};

fn pinned_rows(store: Rc<Store>) -> Rc<Rows> {
    Rows::open(
        store,
        Filter {
            pinned_only: true,
            ..Default::default()
        },
        40,
        SIZES,
        false,
        None,
    )
}

#[test]
fn following_a_pin_lands_on_its_new_row_not_the_top() {
    let store = Store::in_memory().expect("store");
    let older = store.insert_text("older", "older", 10).expect("older");
    let newer = store.insert_text("newer", "newer", 20).expect("newer");
    store.set_pinned(older, true, 30).expect("pinned");
    store.set_pinned(newer, true, 31).expect("pinned");
    store
        .move_pinned(older, cp_store::PinMove::Down, 32)
        .expect("moved");
    let rows = pinned_rows(Rc::new(store));
    assert_eq!(landing_of(&rows, None, 0), 0);
    assert_eq!(landing_of(&rows, Some(older), 0), 1);
    assert_eq!(landing_of(&rows, Some(newer), 0), 0);
}

#[test]
fn a_pin_that_left_the_page_stays_where_it_was_not_the_top() {
    let store = Store::in_memory().expect("store");
    let older = store.insert_text("older", "older", 10).expect("older");
    let newer = store.insert_text("newer", "newer", 20).expect("newer");
    store.set_pinned(older, true, 30).expect("pinned");
    store.set_pinned(newer, true, 31).expect("pinned");
    let rows = pinned_rows(Rc::new(store));
    assert_eq!(landing_of(&rows, Some(99), 1), 1);
    assert_eq!(landing_of(&rows, Some(99), 0), 0);
    assert_eq!(landing_of(&rows, Some(99), 80), 1);
}

#[test]
fn an_empty_list_has_nowhere_to_land() {
    let rows = pinned_rows(Rc::new(Store::in_memory().expect("store")));
    assert_eq!(landing_of(&rows, Some(1), 0), -1);
    assert_eq!(landing_of(&rows, None, 0), -1);
}
