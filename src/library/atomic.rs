use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::{fs, io::Write, path::Path};

pub(super) fn replace_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut staged = tempfile::NamedTempFile::new_in(path.parent().context("Missing parent.")?)?;
    staged.write_all(bytes)?;
    staged.as_file().sync_all()?;
    staged.persist(path).map_err(|e| e.error)?;
    Ok(())
}

pub(super) fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(value)?;
    if let Ok(previous) = fs::read(path)
        && serde_json::from_slice::<serde_json::Value>(&previous).is_ok()
    {
        replace_bytes(&path.with_extension("json.bak"), &previous)?;
    }
    replace_bytes(path, &bytes)
}

pub(super) fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let primary = fs::read(path)
        .map_err(anyhow::Error::from)
        .and_then(|bytes| Ok(serde_json::from_slice(&bytes)?));
    primary.or_else(|primary_error| {
        let backup = path.with_extension("json.bak");
        let bytes = fs::read(&backup)
            .with_context(|| format!("Cannot read {}: {primary_error}", path.display()))?;
        tracing::warn!(path = %path.display(), "Recovering previous-good metadata backup");
        Ok(serde_json::from_slice(&bytes)?)
    })
}
