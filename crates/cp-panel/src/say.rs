use cp_core::tongue::Tongue;
use std::sync::atomic::{AtomicU8, Ordering};

static TONGUE: AtomicU8 = AtomicU8::new(Tongue::Spanish as u8);

pub fn tongue_for(locale: Option<&str>) -> Tongue {
    let asked = locale
        .map(str::to_owned)
        .or_else(sys_locale::get_locale)
        .unwrap_or_default();
    Tongue::from_tag(&asked)
}

pub fn adopt(tongue: Tongue) {
    TONGUE.store(tongue as u8, Ordering::Relaxed);
}

pub fn tongue() -> Tongue {
    match TONGUE.load(Ordering::Relaxed) {
        1 => Tongue::English,
        2 => Tongue::Chinese,
        _ => Tongue::Spanish,
    }
}

pub fn pick(es: &'static str, en: &'static str, zh: &'static str) -> &'static str {
    tongue().pick(es, en, zh)
}

pub fn pick_in(
    tongue: Tongue,
    es: &'static str,
    en: &'static str,
    zh: &'static str,
) -> &'static str {
    tongue.pick(es, en, zh)
}

#[cfg(test)]
#[path = "say_test.rs"]
mod tests;
