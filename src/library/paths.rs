use super::Library;
use anyhow::{Result, ensure};
use std::path::PathBuf;

impl Library {
    pub(super) fn document_dir(&self, id: &str) -> Result<PathBuf> {
        ensure!(
            id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid document identifier."
        );
        Ok(self.root.join("documents").join(id))
    }
}
