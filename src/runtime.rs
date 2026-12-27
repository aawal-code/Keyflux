use std::{
    env,
    fs::{self, File, OpenOptions, TryLockError},
    path::PathBuf,
};

use anyhow::{Context, Result};

pub fn app_data() -> Result<PathBuf> {
    let parent = env::var_os("LOCALAPPDATA").context("Local AppData is unavailable")?;
    Ok(PathBuf::from(parent).join("Keyflux"))
}

pub enum Lease {
    Desktop,
    Hardware,
}

impl Lease {
    /// The operating system releases the lease when the handle closes, even after a crash.
    pub fn try_acquire(self) -> Result<Option<File>> {
        let filename = match self {
            Self::Desktop => "desktop.lock",
            Self::Hardware => "hardware.lock",
        };
        let directory = app_data()?;
        fs::create_dir_all(&directory)?;
        try_lock(&directory.join(filename))
    }
}

fn try_lock(path: &std::path::Path) -> Result<Option<File>> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_handles_cannot_hold_the_same_hardware_lease() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hardware.lock");
        let owner = try_lock(&path).unwrap().unwrap();
        assert!(try_lock(&path).unwrap().is_none());
        drop(owner);
        assert!(try_lock(&path).unwrap().is_some());
    }
}
