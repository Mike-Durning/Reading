use super::{ReaderSettings, ReadingSession};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct DocumentRecord {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub original_name: String,
    pub format: String,
    pub added_at: i64,
    pub last_opened_at: Option<i64>,
    pub total_words: usize,
    pub source_bytes: u64,
    pub text_bytes: u64,
    pub payload_bytes: u64,
    pub compressed: bool,
    pub position: usize,
    pub finished: bool,
    pub settings: ReaderSettings,
    pub sessions: Vec<ReadingSession>,
}

impl DocumentRecord {
    pub fn progress(&self) -> f32 {
        if self.finished {
            1.0
        } else {
            self.position as f32 / self.total_words.max(1) as f32
        }
    }
}

pub(crate) struct LoadedDocument {
    pub record: DocumentRecord,
    pub text: String,
}
