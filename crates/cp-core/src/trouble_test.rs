use super::*;
use crate::tongue::Tongue;

#[test]
fn every_trouble_comes_back_from_its_own_key() {
    for one in ALL {
        assert_eq!(Trouble::from_key(one.key()), Some(one), "{one:?}");
    }
}

#[test]
fn no_two_troubles_share_a_key() {
    for (at, one) in ALL.iter().enumerate() {
        for other in &ALL[at + 1..] {
            assert_ne!(one.key(), other.key());
        }
    }
}

#[test]
fn a_key_nobody_sends_is_no_trouble_at_all() {
    assert_eq!(Trouble::from_key(""), None);
    assert_eq!(Trouble::from_key("the panel is not answering"), None);
    assert_eq!(Trouble::from_key("Stopped"), None);
}

#[test]
fn a_key_survives_the_line_it_travelled_on() {
    assert_eq!(Trouble::from_key("stopped\r"), Some(Trouble::Stopped));
}

#[test]
fn keys_travel_as_a_single_word() {
    for one in ALL {
        assert!(
            one.key()
                .chars()
                .all(|said| said.is_ascii_lowercase() || said == '-'),
            "«{}» would not survive the line it travels on",
            one.key()
        );
    }
}

#[test]
fn each_trouble_is_worded_in_every_tongue_and_they_differ() {
    for one in ALL {
        let said: Vec<&str> = Tongue::ALL
            .into_iter()
            .map(|tongue| one.worded(tongue))
            .collect();
        assert!(said.iter().all(|one| !one.is_empty()), "{one:?}");
        assert_ne!(said[0], said[1], "{one:?} was left untranslated");
        assert_ne!(said[1], said[2], "{one:?} was left untranslated");
    }
}

#[test]
fn no_two_troubles_read_the_same() {
    for tongue in Tongue::ALL {
        for (at, one) in ALL.iter().enumerate() {
            for other in &ALL[at + 1..] {
                assert_ne!(one.worded(tongue), other.worded(tongue));
            }
        }
    }
}

#[test]
fn the_english_words_are_the_ones_the_log_already_used() {
    assert_eq!(
        Trouble::Stopped.worded(Tongue::English),
        "the panel stopped watching the clipboard"
    );
    assert_eq!(
        Trouble::ClipboardDenied.worded(Tongue::English),
        crate::capture::Unreadable::Denied.said()
    );
    assert_eq!(
        Trouble::Unsteady.worded(Tongue::Spanish),
        "el panel no se mantiene abierto; reinicia CoPanda"
    );
}

#[test]
fn the_settings_window_has_words_for_every_key() {
    let locales = include_str!("../../../app/src/locales.ts");
    for one in ALL {
        let key = one.key();
        assert!(
            locales.contains(&format!("  {key}: \"panel"))
                || locales.contains(&format!("  \"{key}\": \"panel")),
            "Settings would say «{key}» as something went wrong"
        );
    }
}

#[test]
fn only_the_notes_that_leave_copying_on_say_it_is_still_keeping() {
    let keeping: Vec<Trouble> = ALL.into_iter().filter(|one| one.still_keeping()).collect();
    assert_eq!(keeping, [Trouble::HistoryReplaced, Trouble::Unemptied]);
}
