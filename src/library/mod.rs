mod atomic;
mod catalog;
mod operations;
mod paths;
mod payload;

use anyhow::{Context, Result};
use std::{fs::File, path::PathBuf};

pub(crate) struct Library {
    pub root: PathBuf,
    _lock: File,
}

impl Library {
    pub fn new(root: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(root.join("documents"))?;
        std::fs::create_dir_all(root.join("fonts"))?;
        std::fs::create_dir_all(root.join("temporary"))?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("library.lock"))?;
        lock.try_lock()
            .context("This library is already in use by another Reading window.")?;
        Ok(Self { root, _lock: lock })
    }
}

#[cfg(test)]
mod recovery_tests;
#[cfg(test)]
mod tests;
