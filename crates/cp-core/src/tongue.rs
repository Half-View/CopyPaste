#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Tongue {
    Spanish = 0,
    English = 1,
    Chinese = 2,
}

impl Tongue {
    pub const ALL: [Tongue; 3] = [Self::Spanish, Self::English, Self::Chinese];

    pub fn from_tag(tag: &str) -> Self {
        let asked = tag.trim().to_lowercase();
        if asked.starts_with("zh") {
            Self::Chinese
        } else if asked.starts_with("es") {
            Self::Spanish
        } else {
            Self::English
        }
    }

    pub fn pick(self, es: &'static str, en: &'static str, zh: &'static str) -> &'static str {
        match self {
            Self::Spanish => es,
            Self::English => en,
            Self::Chinese => zh,
        }
    }
}
