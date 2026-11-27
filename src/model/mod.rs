mod document;
mod session;
mod settings;

pub(crate) use document::{DocumentRecord, LoadedDocument};
pub(crate) use session::ReadingSession;
pub(crate) use settings::{MAX_WPM, MIN_WPM, Preferences, ReaderSettings};
