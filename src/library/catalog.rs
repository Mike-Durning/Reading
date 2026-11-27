use super::{Library, atomic};
use crate::model::{DocumentRecord, Preferences};
use anyhow::{Context, Result, ensure};

impl Library {
    pub fn catalog(&self) -> Result<(Vec<DocumentRecord>, Vec<String>)> {
        let mut records = Vec::new();
        let mut warnings = Vec::new();
        for entry in std::fs::read_dir(self.root.join("documents"))? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let id = entry.file_name().to_string_lossy().into_owned();
            if id.starts_with('.') {
                continue;
            }
            match self.read_record(&id) {
                Ok(record) => records.push(record),
                Err(error) => {
                    warnings.push(format!("Could not load library entry {id}: {error:#}"))
                }
            }
        }
        records.sort_by(|a, b| {
            b.last_opened_at
                .cmp(&a.last_opened_at)
                .then(b.added_at.cmp(&a.added_at))
        });
        Ok((records, warnings))
    }

    pub fn read_record(&self, id: &str) -> Result<DocumentRecord> {
        let path = self.document_dir(id)?.join("metadata.json");
        let mut record: DocumentRecord = atomic::read_json(&path)?;
        ensure!(
            record.schema_version == 1,
            "This document uses a newer storage format."
        );
        ensure!(record.id == id, "Document metadata identifier mismatch.");
        record.settings.validate();
        let (compressed, size) =
            super::payload::storage_info(&self.document_dir(id)?.join("payload.zip"))?;
        record.compressed = compressed;
        record.payload_bytes = size;
        Ok(record)
    }

    pub fn preferences(&self) -> Result<Preferences> {
        let path = self.root.join("preferences.json");
        if !path.exists() && !path.with_extension("json.bak").exists() {
            return Ok(Preferences::default());
        }
        let prefs: Preferences = atomic::read_json(&path)?;
        ensure!(prefs.schema_version == 1, "Unsupported preferences format.");
        Ok(prefs)
    }

    pub fn save_preferences(&self, prefs: &Preferences) -> Result<()> {
        atomic::write_json(&self.root.join("preferences.json"), prefs)
            .context("Could not save app preferences.")
    }

    pub fn save(&self, record: &DocumentRecord) -> Result<()> {
        let mut snapshot = record.clone();
        let existing = self.read_record(&record.id)?;
        snapshot.compressed = existing.compressed;
        snapshot.payload_bytes = existing.payload_bytes;
        atomic::write_json(
            &self.document_dir(&record.id)?.join("metadata.json"),
            &snapshot,
        )
        .context("Could not save reading progress.")
    }
}
