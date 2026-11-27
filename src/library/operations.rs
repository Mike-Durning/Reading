use super::{Library, atomic, payload};
use crate::{
    documents,
    model::{DocumentRecord, LoadedDocument, ReaderSettings},
};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::path::Path;

impl Library {
    pub fn import_path(
        &self,
        path: &Path,
        compressed: bool,
        settings: ReaderSettings,
    ) -> Result<LoadedDocument> {
        let size = std::fs::metadata(path)?.len();
        ensure!(size <= 512 * 1024 * 1024, "Import files up to 512 MiB.");
        let bytes = std::fs::read(path).context("Could not read the selected document.")?;
        let name = path
            .file_name()
            .context("Missing file name.")?
            .to_string_lossy();
        self.import_bytes(&bytes, &name, None, compressed, settings)
    }

    pub fn import_bytes(
        &self,
        bytes: &[u8],
        name: &str,
        title: Option<&str>,
        compressed: bool,
        settings: ReaderSettings,
    ) -> Result<LoadedDocument> {
        let id = format!("{:x}", Sha256::digest(bytes));
        let destination = self.document_dir(&id)?;
        if destination.exists() {
            return self.open(&id);
        }
        let extracted = documents::extract(bytes, name)?;
        ensure!(
            extracted.text.len() <= 128 * 1024 * 1024,
            "Extracted text exceeds 128 MiB."
        );
        let total_words = extracted.text.split_whitespace().count();
        let fallback = Path::new(name)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        let title = title
            .filter(|t| !t.trim().is_empty())
            .map(str::to_owned)
            .or(extracted.title)
            .unwrap_or_else(|| fallback.into_owned());
        let archive = payload::encode(bytes, &extracted.text, compressed)?;
        let record = DocumentRecord {
            schema_version: 1,
            id,
            title,
            original_name: name.into(),
            format: Path::new(name)
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_uppercase(),
            added_at: chrono::Utc::now().timestamp_millis(),
            last_opened_at: None,
            total_words,
            source_bytes: bytes.len() as u64,
            text_bytes: extracted.text.len() as u64,
            payload_bytes: archive.len() as u64,
            compressed,
            position: 0,
            finished: false,
            settings,
            sessions: Vec::new(),
        };
        let staging = tempfile::Builder::new()
            .prefix(".import-")
            .tempdir_in(self.root.join("documents"))?;
        atomic::replace_bytes(&staging.path().join("payload.zip"), &archive)?;
        atomic::write_json(&staging.path().join("metadata.json"), &record)?;
        std::fs::rename(staging.path(), &destination)
            .context("Could not publish imported document.")?;
        Ok(LoadedDocument {
            record,
            text: extracted.text,
        })
    }

    pub fn open(&self, id: &str) -> Result<LoadedDocument> {
        let record = self.read_record(id)?;
        let text = payload::read_text(&self.document_dir(id)?.join("payload.zip"))?;
        ensure!(
            text.split_whitespace().count() == record.total_words,
            "Cached text and document metadata disagree."
        );
        Ok(LoadedDocument { record, text })
    }

    pub fn compress(&self, id: &str, compressed: bool) -> Result<DocumentRecord> {
        let mut record = self.read_record(id)?;
        if record.compressed == compressed {
            return Ok(record);
        }
        let directory = self.document_dir(id)?;
        let (source, text) = payload::decode(&std::fs::read(directory.join("payload.zip"))?)?;
        let archive = payload::encode(&source, &text, compressed)?;
        atomic::replace_bytes(&directory.join("payload.zip"), &archive)?;
        record.compressed = compressed;
        record.payload_bytes = archive.len() as u64;
        atomic::write_json(&directory.join("metadata.json"), &record)?;
        Ok(record)
    }
}
