use std::{
    env,
    fs::{self, File, OpenOptions, TryLockError},
    path::PathBuf,
};

use anyhow::{Context, Result};

pub fn app_data() -> Result<PathBuf> {
    let parent = env::var_os("LOCALAPPDATA").context("Local AppData is unavailable")?;
    Ok(PathBuf::from(parent).join("Keystone"))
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
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join(filename))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }
}
