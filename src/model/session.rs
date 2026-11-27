use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct ReadingSession {
    pub id: String,
    pub opened_at: i64,
    pub updated_at: i64,
    pub closed_at: Option<i64>,
    pub start_position: usize,
    pub end_position: usize,
    pub words_advanced: u64,
    pub active_ms: u64,
}

impl ReadingSession {
    pub fn new(position: usize) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: format!("{}-{}", now.timestamp_micros(), std::process::id()),
            opened_at: now.timestamp_millis(),
            updated_at: now.timestamp_millis(),
            closed_at: None,
            start_position: position,
            end_position: position,
            words_advanced: 0,
            active_ms: 0,
        }
    }
}
