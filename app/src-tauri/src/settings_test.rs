use super::*;

#[test]
fn what_the_window_does_not_own_is_taken_from_the_file() {
    let was = Config {
        welcomed: Some("3.4.0".into()),
        panel_width: Some(360),
        panel_height: Some(400),
        pinned_only: true,
        theme: cp_config::Theme::Dark,
        ..Config::default()
    };
    let asked = Config {
        theme: cp_config::Theme::Light,
        ..Config::default()
    };
    let kept = kept_from_the_panel(Some(&was), asked);
    assert_eq!(kept.theme, cp_config::Theme::Light);
    assert_eq!(kept.welcomed.as_deref(), Some("3.4.0"));
    assert_eq!(kept.panel_width, Some(360));
    assert_eq!(kept.panel_height, Some(400));
    assert!(
        kept.pinned_only,
        "saving the window must not put the pin filter back to off"
    );
}

#[test]
fn with_nothing_on_disk_the_pin_filter_stays_off() {
    let kept = kept_from_the_panel(None, Config::default());
    assert!(!kept.pinned_only);
    assert_eq!(kept.welcomed, None);
    assert_eq!(kept.panel_width, None);
    assert_eq!(kept.panel_height, None);
}
