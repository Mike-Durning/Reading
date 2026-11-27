use crate::{
    model::{DocumentRecord, Preferences, ReaderSettings},
    reading::Reader,
    typography::{FontChoice, LoadedFont},
};
use std::path::PathBuf;

pub(crate) enum Command {
    Import,
    ImportPaths(Vec<PathBuf>),
    Paste,
    ApplyText(String, String),
    Sample,
    Open(String),
    TogglePlayback,
    Stop,
    Restart,
    Step(i32),
    Seek(usize),
    Jump(String),
    AdjustSpeed(i32),
    Settings(ReaderSettings),
    Preferences(Preferences),
    Save,
    SettingsDialog,
    FontDialog,
    JumpDialog,
    CloseDialog,
    Escape,
    Fullscreen,
    Font(FontChoice),
    ImportFont,
    Compress(Vec<String>, bool),
}

pub(super) enum Job {
    Open(String),
    Import {
        paths: Option<Vec<PathBuf>>,
        settings: ReaderSettings,
        compressed: bool,
    },
    Paste {
        text: String,
        title: String,
        settings: ReaderSettings,
        compressed: bool,
    },
    Font(FontChoice),
    RestoreFont(String),
    ImportFont,
    Compress(Vec<String>, bool),
    Save {
        record: Option<Box<DocumentRecord>>,
        preferences: Preferences,
    },
    Shutdown {
        record: Option<Box<DocumentRecord>>,
        preferences: Preferences,
    },
    Stop,
}

pub(super) enum Event {
    Ready(Vec<DocumentRecord>, Preferences, Vec<String>),
    FontCatalog(Vec<FontChoice>),
    Catalog(Vec<DocumentRecord>),
    Opened(Box<DocumentRecord>, Box<Reader>),
    FontLoaded(LoadedFont),
    Compressed(Vec<DocumentRecord>),
    Saved,
    Done(String),
    Error(String),
    Fatal(String),
    ShutdownReady,
}
