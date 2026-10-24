use super::*;

#[test]
fn a_locale_picks_spanish_english_or_chinese() {
    assert_eq!(tongue_for(Some("es")), Tongue::Spanish);
    assert_eq!(tongue_for(Some("es-CL")), Tongue::Spanish);
    assert_eq!(tongue_for(Some("ES-mx")), Tongue::Spanish);
    assert_eq!(tongue_for(Some("en")), Tongue::English);
    assert_eq!(tongue_for(Some("en-GB")), Tongue::English);
    assert_eq!(tongue_for(Some("pt-BR")), Tongue::English);
    assert_eq!(tongue_for(Some("fr")), Tongue::English);
    assert_eq!(tongue_for(Some("de-DE")), Tongue::English);
    assert_eq!(tongue_for(Some("")), Tongue::English);
    assert_eq!(tongue_for(Some("zh")), Tongue::Chinese);
    assert_eq!(tongue_for(Some("zh-CN")), Tongue::Chinese);
    assert_eq!(tongue_for(Some("zh-Hans")), Tongue::Chinese);
    assert_eq!(tongue_for(Some("ZH-tw")), Tongue::Chinese);
}

#[test]
fn what_was_chosen_is_what_is_said() {
    assert_eq!(pick_in(Tongue::Spanish, "hola", "hello", "你好"), "hola");
    assert_eq!(pick_in(Tongue::English, "hola", "hello", "你好"), "hello");
    assert_eq!(pick_in(Tongue::Chinese, "hola", "hello", "你好"), "你好");
}

#[test]
fn the_panel_speaks_spanish_until_somebody_says_otherwise() {
    assert_eq!(
        pick("hola", "hello", "你好"),
        pick_in(tongue(), "hola", "hello", "你好")
    );
}

#[test]
fn adopting_the_tongue_already_spoken_changes_nothing() {
    let now = tongue();
    adopt(now);
    assert_eq!(tongue(), now);
}
