use super::{lock_said, tongue, worded};
use cp_core::tongue::Tongue;
use tauri::image::Image;

const WINDOWS: &[u8] = include_bytes!("../icons/tray/windows-32.png");
const MACOS: &[u8] = include_bytes!("../icons/tray/macos@2x.png");

fn ink(png: &[u8]) -> (u32, usize) {
    let art = Image::from_bytes(png).expect("the icon is a png");
    let pixels = art.rgba();
    let (sum, seen) = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .fold((0u64, 0usize), |(sum, seen), px| {
            if px[3] < 128 {
                return (sum, seen);
            }
            let grey = (px[0] as u64 * 299 + px[1] as u64 * 587 + px[2] as u64 * 114) / 1000;
            (sum + grey, seen + 1)
        });
    assert!(seen > 0, "the icon is transparent through and through");
    ((sum / seen as u64) as u32, seen)
}

#[test]
fn the_bar_icon_on_macos_is_pale_because_the_system_paints_it_itself() {
    let (grey, _) = ink(MACOS);
    assert!(grey > 200, "the macOS template has to be pale: {grey}");
}

#[test]
fn a_locale_picks_its_tongue() {
    assert_eq!(tongue(Some("en")), Tongue::English);
    assert_eq!(tongue(Some("en-GB")), Tongue::English);
    assert_eq!(tongue(Some("es")), Tongue::Spanish);
    assert_eq!(tongue(Some("es-CL")), Tongue::Spanish);
    assert_eq!(tongue(Some("ES-mx")), Tongue::Spanish);
    assert_eq!(tongue(Some("pt-BR")), Tongue::English);
    assert_eq!(tongue(Some("fr")), Tongue::English);
    assert_eq!(tongue(Some("de-DE")), Tongue::English);
    assert_eq!(tongue(Some("zh")), Tongue::Chinese);
    assert_eq!(tongue(Some("zh-CN")), Tongue::Chinese);
    assert_eq!(tongue(Some("zh-Hans")), Tongue::Chinese);
    assert_eq!(tongue(Some("ZH-tw")), Tongue::Chinese);
}

#[test]
fn the_windows_icon_is_dark_enough_for_a_light_bar() {
    let (grey, seen) = ink(WINDOWS);
    assert!(seen > 64, "the Windows icon has hardly any ink: {seen}");
    assert!(grey < 200, "on a light bar it would not show: {grey}");
}

#[test]
fn the_words_come_in_the_order_the_menu_was_built() {
    for tongue in Tongue::ALL {
        let said = worded(tongue);
        assert_eq!(said.len(), 5, "reword zips these against the live items");
        let panel = if tongue == Tongue::Chinese {
            "面板"
        } else {
            "panel"
        };
        assert!(
            said[0].to_lowercase().contains(panel),
            "the first item shows the panel: {}",
            said[0]
        );
        assert_eq!(
            said[2],
            lock_said(tongue, false, false),
            "without a live keybag the third item offers to lock: {}",
            said[2]
        );
        assert!(
            said[3].to_lowercase().contains(panel),
            "the fourth item restarts it: {}",
            said[3]
        );
        assert!(
            said[4].to_lowercase().contains("copanda"),
            "the last one leaves: {}",
            said[4]
        );
    }
}

#[test]
fn the_lock_row_asks_to_unlock_only_when_sealed() {
    for tongue in Tongue::ALL {
        let open = lock_said(tongue, true, false);
        let shut = lock_said(tongue, true, true);
        assert_ne!(open, shut);
        assert!(
            !shut.chars().any(char::is_whitespace) || shut.contains('…') || shut.contains("..."),
            "sealed points at a further step: {shut}"
        );
        match tongue {
            Tongue::Chinese => {
                assert!(open.contains("锁定"));
                assert!(shut.contains("解除"));
            }
            Tongue::English => {
                assert!(open.to_lowercase().contains("lock"));
                assert!(shut.to_lowercase().contains("unlock"));
            }
            Tongue::Spanish => {
                assert!(open.to_lowercase().contains("bloquear"));
                assert!(shut.to_lowercase().contains("desbloquear"));
            }
        }
    }
}

#[test]
fn the_three_tongues_say_different_things_item_by_item() {
    let es = worded(Tongue::Spanish);
    let en = worded(Tongue::English);
    let zh = worded(Tongue::Chinese);
    for ((one, other), third) in es.iter().zip(en.iter()).zip(zh.iter()) {
        assert_ne!(one, other, "«{one}» was left untranslated");
        assert_ne!(other, third, "«{other}» was left untranslated");
    }
}
