use std::sync::{Arc, Mutex, PoisonError};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kept {
    pub tongue: cp_core::tongue::Tongue,
    pub theme: cp_config::Theme,
    pub hides: bool,
    pub pinned_only: bool,
    pub look: Look,
    pub panel_width: f32,
    pub panel_height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub size: cp_config::TextSize,
    pub density: cp_config::Density,
    pub accent: cp_config::Accent,
    pub font: &'static str,
    pub mono: &'static str,
}

impl Default for Look {
    fn default() -> Self {
        let fonts = cp_config::look::fonts_here();
        Self {
            size: cp_config::TextSize::default(),
            density: cp_config::Density::default(),
            accent: cp_config::Accent::default(),
            font: fonts.text.family,
            mono: fonts.code.family,
        }
    }
}

pub fn look_of(
    config: &cp_config::Config,
    fonts: &cp_config::look::Fonts,
    dir: &std::path::Path,
    exists: &dyn Fn(&std::path::Path) -> bool,
) -> Look {
    use cp_config::look::family_of;
    Look {
        size: config.text_size,
        density: config.density,
        accent: config.accent,
        font: family_of(config.font.as_deref(), fonts.text, fonts.texts, dir, exists),
        mono: family_of(
            config.code_font.as_deref(),
            fonts.code,
            fonts.codes,
            dir,
            exists,
        ),
    }
}

impl Kept {
    pub fn light(&self, the_system_is_light: bool) -> bool {
        light_for(self.theme, the_system_is_light)
    }
}

#[derive(Clone)]
pub struct Shelf(Arc<Mutex<Kept>>);

impl Shelf {
    pub fn new(kept: Kept) -> Self {
        Self(Arc::new(Mutex::new(kept)))
    }

    pub fn get(&self) -> Kept {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set(&self, kept: Kept) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = kept;
    }

    pub fn renew(&self) -> Kept {
        self.renew_from(crate::here::data_dir().as_deref())
    }

    pub fn renew_from(&self, dir: Option<&std::path::Path>) -> Kept {
        let kept = read_from(dir);
        self.set(kept);
        kept
    }

    pub fn remember_pinned(&self, on: bool) {
        self.remember_pinned_in(crate::here::data_dir().as_deref(), on);
    }

    pub fn remember_pinned_in(&self, dir: Option<&std::path::Path>, on: bool) {
        let mut kept = self.get();
        kept.pinned_only = on;
        self.set(kept);
        let Some(dir) = dir else {
            return;
        };
        let path = cp_config::at(dir);
        let Ok(mut config) = cp_config::read(&path) else {
            return;
        };
        config.pinned_only = on;
        if let Err(why) = cp_config::write(&path, &config) {
            crate::note::note(&format!("the pinned filter could not be kept: {why}"));
        }
    }
}

pub fn light_for(asked: cp_config::Theme, the_system_is_light: bool) -> bool {
    match asked {
        cp_config::Theme::Light => true,
        cp_config::Theme::Dark => false,
        cp_config::Theme::System => the_system_is_light,
    }
}

pub fn resolve(config: Option<&cp_config::Config>) -> Kept {
    let (panel_width, panel_height) = config.map_or(
        (
            f32::from(cp_config::PANEL_WIDTH),
            f32::from(cp_config::PANEL_HEIGHT),
        ),
        cp_config::panel_size,
    );
    Kept {
        tongue: crate::say::tongue_for(config.and_then(|kept| kept.locale.as_deref())),
        theme: config.map_or(cp_config::Theme::System, |kept| kept.theme),
        hides: config.is_none_or(|kept| kept.hides_when_left),
        pinned_only: config.is_some_and(|kept| kept.pinned_only),
        look: config.map_or_else(Look::default, |kept| {
            look_of(
                kept,
                &cp_config::look::fonts_here(),
                &cp_config::look::fonts_dir_here(),
                &|path: &std::path::Path| path.exists(),
            )
        }),
        panel_width,
        panel_height,
    }
}

pub fn read() -> Kept {
    read_from(crate::here::data_dir().as_deref())
}

pub fn read_from(dir: Option<&std::path::Path>) -> Kept {
    let config = dir.and_then(|dir| cp_config::read(&cp_config::at(dir)).ok());
    resolve(config.as_ref())
}

#[cfg(test)]
#[path = "kept_test.rs"]
mod tests;
