use super::*;

fn config(locale: Option<&str>, theme: cp_config::Theme, hides: bool) -> cp_config::Config {
    cp_config::Config {
        locale: locale.map(str::to_owned),
        theme,
        hides_when_left: hides,
        ..cp_config::Config::default()
    }
}

#[test]
fn an_explicit_theme_beats_the_system_and_system_follows_it() {
    assert!(light_for(cp_config::Theme::Light, false));
    assert!(!light_for(cp_config::Theme::Dark, true));
    assert!(light_for(cp_config::Theme::System, true));
    assert!(!light_for(cp_config::Theme::System, false));
}

#[test]
fn without_a_config_the_panel_follows_the_system_and_hides_when_left() {
    let kept = resolve(None);
    assert!(kept.light(true));
    assert!(!kept.light(false));
    assert!(kept.hides);
}

#[test]
fn a_config_decides_language_theme_and_hiding_in_one_go() {
    let kept = resolve(Some(&config(Some("en-US"), cp_config::Theme::Dark, false)));
    assert_eq!(
        kept,
        Kept {
            tongue: cp_core::tongue::Tongue::English,
            theme: cp_config::Theme::Dark,
            hides: false,
            pinned_only: false,
            look: Look::default(),
            panel_width: f32::from(cp_config::PANEL_WIDTH),
            panel_height: f32::from(cp_config::PANEL_HEIGHT),
        }
    );
    assert!(
        !kept.light(true),
        "a chosen dark stays dark on a light system"
    );
    let kept = resolve(Some(&config(Some("es-CL"), cp_config::Theme::Light, true)));
    assert_eq!(kept.tongue, cp_core::tongue::Tongue::Spanish);
    assert!(
        kept.light(false),
        "a chosen light stays light on a dark system"
    );
    assert!(kept.hides);
}

#[test]
fn the_shelf_hands_out_what_was_last_set_across_clones() {
    let one = Shelf::new(resolve(None));
    let other = one.clone();
    let wanted = Kept {
        tongue: cp_core::tongue::Tongue::English,
        theme: cp_config::Theme::Light,
        hides: false,
        pinned_only: false,
        look: Look {
            accent: cp_config::Accent::Rose,
            ..Look::default()
        },
        panel_width: f32::from(cp_config::PANEL_WIDTH),
        panel_height: f32::from(cp_config::PANEL_HEIGHT),
    };
    other.set(wanted);
    assert_eq!(one.get(), wanted);
}

#[test]
fn renewing_reads_what_the_settings_say_now() {
    let dir = tempfile::tempdir().expect("dir");
    let shelf = Shelf::new(resolve(None));
    let written = config(Some("en-GB"), cp_config::Theme::Dark, false);
    cp_config::write(&cp_config::at(dir.path()), &written).expect("written");
    let kept = shelf.renew_from(Some(dir.path()));
    assert_eq!(kept, resolve(Some(&written)));
    assert_eq!(shelf.get(), kept, "the shelf holds what was just read");
}

#[test]
fn with_nowhere_to_read_from_the_defaults_rule() {
    assert_eq!(read_from(None), resolve(None));
}

#[test]
fn the_pinned_filter_is_off_until_the_settings_say_otherwise() {
    assert!(!resolve(None).pinned_only);
    assert!(
        !resolve(Some(&cp_config::Config::default())).pinned_only,
        "a fresh install shows everything"
    );
    let asked = cp_config::Config {
        pinned_only: true,
        ..cp_config::Config::default()
    };
    assert!(resolve(Some(&asked)).pinned_only);
}

#[test]
fn remembering_the_pinned_filter_outlives_the_shelf_it_was_set_on() {
    let dir = tempfile::tempdir().expect("dir");
    let shelf = Shelf::new(resolve(None));
    cp_config::write(&cp_config::at(dir.path()), &cp_config::Config::default()).expect("written");

    shelf.remember_pinned_in(Some(dir.path()), true);
    assert!(shelf.get().pinned_only, "the shelf answers right away");
    assert!(
        read_from(Some(dir.path())).pinned_only,
        "and a shelf that knows nothing reads it back from disk"
    );

    shelf.remember_pinned_in(Some(dir.path()), false);
    assert!(!shelf.get().pinned_only);
    assert!(!read_from(Some(dir.path())).pinned_only);
}

#[test]
fn remembering_the_pinned_filter_leaves_the_other_settings_alone() {
    let dir = tempfile::tempdir().expect("dir");
    let written = config(Some("es-CL"), cp_config::Theme::Dark, false);
    cp_config::write(&cp_config::at(dir.path()), &written).expect("written");
    Shelf::new(resolve(None)).remember_pinned_in(Some(dir.path()), true);
    let landed = cp_config::read(&cp_config::at(dir.path())).expect("reads");
    assert_eq!(
        landed,
        cp_config::Config {
            pinned_only: true,
            ..written
        }
    );
}

#[test]
fn with_nowhere_to_write_to_the_pinned_filter_still_holds_in_memory() {
    let shelf = Shelf::new(resolve(None));
    shelf.remember_pinned_in(None, true);
    assert!(shelf.get().pinned_only);
}

#[test]
fn without_a_config_the_panel_looks_as_it_always_did() {
    let look = resolve(None).look;
    assert_eq!(look.size, cp_config::TextSize::Normal);
    assert_eq!(look.density, cp_config::Density::Normal);
    assert_eq!(look.accent, cp_config::Accent::Indigo);
    assert_eq!(look.font, cp_config::look::fonts_here().text.family);
    assert_eq!(look.mono, cp_config::look::fonts_here().code.family);
}

#[test]
fn the_look_chosen_reaches_the_panel_and_a_missing_font_does_not() {
    let chosen = cp_config::Config {
        text_size: cp_config::TextSize::Larger,
        density: cp_config::Density::Comfortable,
        accent: cp_config::Accent::Teal,
        font: Some("avenir-next".into()),
        code_font: Some("sf-mono".into()),
        ..cp_config::Config::default()
    };
    let dir = std::path::Path::new("/fonts");
    let look = look_of(
        &chosen,
        &cp_config::look::MAC,
        dir,
        &|path: &std::path::Path| path.ends_with("Avenir Next.ttc"),
    );
    assert_eq!(look.size, cp_config::TextSize::Larger);
    assert_eq!(look.density, cp_config::Density::Comfortable);
    assert_eq!(look.accent, cp_config::Accent::Teal);
    assert_eq!(look.font, "Avenir Next");
    assert_eq!(look.mono, "Menlo");
}

#[test]
fn a_config_with_a_look_is_read_from_the_file() {
    let dir = tempfile::tempdir().expect("a folder");
    let chosen = cp_config::Config {
        accent: cp_config::Accent::Amber,
        density: cp_config::Density::Compact,
        ..cp_config::Config::default()
    };
    cp_config::write(&cp_config::at(dir.path()), &chosen).expect("writes");
    let look = read_from(Some(dir.path())).look;
    assert_eq!(look.accent, cp_config::Accent::Amber);
    assert_eq!(look.density, cp_config::Density::Compact);
}
