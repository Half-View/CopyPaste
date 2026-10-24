//! Panel lock: unlock + recovery passwords and idle timeout.
//!
//! Passwords are stored as Argon2id PHC hashes. This gates the panel UI; the
//! history database stays as it is on disk.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Argon2, Algorithm, Params, Version};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FILE: &str = "lock.keybag";
pub const SESSION: &str = "lock.session";
/// Set while the panel must stay locked after an OS lock (or idle seal), until a password unlock.
pub const SEALED: &str = "lock.sealed";
pub const IDLE_MINUTES: u16 = 15;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the file: {0}")]
    File(#[from] std::io::Error),
    #[error("the keybag is not valid TOML: {0}")]
    Malformed(#[from] toml::de::Error),
    #[error("the keybag could not be written: {0}")]
    Unwritable(#[from] toml::ser::Error),
    #[error("the password is wrong")]
    BadPassword,
    #[error("the keybag is damaged")]
    Damaged,
    #[error("the unlock and recovery passwords must differ")]
    SamePasswords,
    #[error("a password must not be empty")]
    EmptyPassword,
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Keybag {
    pub idle_minutes: u16,
    pub unlock: String,
    pub recovery: String,
}

impl Default for Keybag {
    fn default() -> Self {
        Self {
            idle_minutes: IDLE_MINUTES,
            unlock: String::new(),
            recovery: String::new(),
        }
    }
}

#[must_use]
pub fn at(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

#[must_use]
pub fn session_at(dir: &Path) -> PathBuf {
    dir.join(SESSION)
}

pub fn read(path: &Path) -> Result<Keybag> {
    let said = std::fs::read_to_string(path)?;
    let bag: Keybag = toml::from_str(&said)?;
    if bag.unlock.is_empty() || bag.recovery.is_empty() {
        return Err(Error::Damaged);
    }
    Ok(bag.sane())
}

pub fn try_read(path: &Path) -> Result<Option<Keybag>> {
    match read(path) {
        Ok(bag) => Ok(Some(bag)),
        Err(Error::File(why)) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(why) => Err(why),
    }
}

pub fn write(path: &Path, bag: &Keybag) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let said = toml::to_string_pretty(&bag.clone().sane())?;
    let temporary = path.with_extension("keybag.new");
    std::fs::write(&temporary, said)?;
    std::fs::rename(&temporary, path)?;
    Ok(())
}

pub fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(why) => Err(why.into()),
    }
}

impl Keybag {
    #[must_use]
    pub fn sane(mut self) -> Self {
        if self.idle_minutes == 0 {
            self.idle_minutes = IDLE_MINUTES;
        }
        self.idle_minutes = self.idle_minutes.min(24 * 60);
        self
    }

    pub fn create(unlock: &str, recovery: &str, idle_minutes: u16) -> Result<Self> {
        refuse_empty(unlock)?;
        refuse_empty(recovery)?;
        if unlock == recovery {
            return Err(Error::SamePasswords);
        }
        Ok(Self {
            idle_minutes: if idle_minutes == 0 {
                IDLE_MINUTES
            } else {
                idle_minutes
            },
            unlock: hash(unlock)?,
            recovery: hash(recovery)?,
        }
        .sane())
    }

    pub fn unlock_ok(&self, password: &str) -> Result<()> {
        verify(password, &self.unlock)
    }

    pub fn recovery_ok(&self, password: &str) -> Result<()> {
        verify(password, &self.recovery)
    }

    pub fn either_ok(&self, password: &str) -> Result<()> {
        self.unlock_ok(password).or_else(|_| self.recovery_ok(password))
    }

    pub fn change_unlock(&mut self, password: &str, new_unlock: &str) -> Result<()> {
        refuse_empty(new_unlock)?;
        self.either_ok(password)?;
        if verify(new_unlock, &self.recovery).is_ok() {
            return Err(Error::SamePasswords);
        }
        self.unlock = hash(new_unlock)?;
        Ok(())
    }

    pub fn change_recovery(&mut self, password: &str, new_recovery: &str) -> Result<()> {
        refuse_empty(new_recovery)?;
        self.either_ok(password)?;
        if verify(new_recovery, &self.unlock).is_ok() {
            return Err(Error::SamePasswords);
        }
        self.recovery = hash(new_recovery)?;
        Ok(())
    }
}

#[must_use]
pub fn sealed_at(dir: &Path) -> PathBuf {
    dir.join(SEALED)
}

#[must_use]
pub fn is_sealed(dir: &Path) -> bool {
    sealed_at(dir).is_file()
}

pub fn mark_sealed(dir: &Path) {
    clear_session(dir);
    if let Some(parent) = sealed_at(dir).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(sealed_at(dir), b"");
}

pub fn clear_sealed(dir: &Path) {
    let _ = std::fs::remove_file(sealed_at(dir));
}

pub fn leave_session(dir: &Path) -> Result<()> {
    if is_sealed(dir) {
        return Ok(());
    }
    let path = session_at(dir);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    std::fs::write(path, at.to_string())?;
    Ok(())
}

pub fn take_session(dir: &Path) -> bool {
    if is_sealed(dir) {
        clear_session(dir);
        return false;
    }
    let path = session_at(dir);
    match std::fs::remove_file(&path) {
        Ok(()) => true,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => false,
    }
}

pub fn clear_session(dir: &Path) {
    let _ = std::fs::remove_file(session_at(dir));
}

fn refuse_empty(password: &str) -> Result<()> {
    if password.is_empty() {
        Err(Error::EmptyPassword)
    } else {
        Ok(())
    }
}

fn hasher() -> Result<Argon2<'static>> {
    #[cfg(not(test))]
    let params = Params::new(64 * 1024, 3, 1, None).map_err(|_| Error::Damaged)?;
    #[cfg(test)]
    let params = Params::new(8, 1, 1, None).map_err(|_| Error::Damaged)?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

fn hash(password: &str) -> Result<String> {
    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    let salt = SaltString::encode_b64(&salt).map_err(|_| Error::Damaged)?;
    hasher()?
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| Error::Damaged)
}

fn verify(password: &str, held: &str) -> Result<()> {
    let parsed = PasswordHash::new(held).map_err(|_| Error::Damaged)?;
    hasher()?
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| Error::BadPassword)
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;
