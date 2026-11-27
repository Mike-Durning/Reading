mod actions;
mod events;
mod jobs;
mod keyboard;
mod lifecycle;
mod messages;
mod worker;

use crate::{
    model::{DocumentRecord, Preferences, ReadingSession},
    reading::Reader,
    typography::FontChoice,
    ui,
};
pub(crate) use messages::Command;
use std::{collections::HashSet, path::PathBuf, time::Instant};
use worker::Worker;

pub(super) struct ReadingApp {
    root: PathBuf,
    worker: Worker,
    documents: Vec<DocumentRecord>,
    preferences: Preferences,
    active: Option<DocumentRecord>,
    session: Option<ReadingSession>,
    reader: Reader,
    fonts: Vec<FontChoice>,
    definitions: egui::FontDefinitions,
    loaded_fonts: HashSet<String>,
    ui: ui::State,
    status: String,
    busy: bool,
    clock: Instant,
    last_checkpoint: f64,
    closing: bool,
    allow_close: bool,
    failed: bool,
}

pub(crate) fn run() -> anyhow::Result<()> {
    let root = crate::platform::library_root()?;
    std::fs::create_dir_all(&root)?;
    let log = std::fs::File::options()
        .create(true)
        .append(true)
        .open(root.join("reading.log"))?;
    let _ = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(std::sync::Mutex::new(log))
        .try_init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 700.0])
            .with_min_inner_size([860.0, 580.0])
            .with_title("Reading — RSVP Reader"),
        ..Default::default()
    };
    eframe::run_native(
        "Reading",
        options,
        Box::new(move |context| {
            ui::install(&context.egui_ctx);
            Ok(Box::new(ReadingApp::new(root, context.egui_ctx.clone())))
        }),
    )
    .map_err(|error| anyhow::anyhow!("{error}"))
}

impl ReadingApp {
    fn new(root: PathBuf, context: egui::Context) -> Self {
        let worker = Worker::start(root.clone(), context);
        Self {
            root,
            worker,
            documents: Vec::new(),
            preferences: Preferences::default(),
            active: None,
            session: None,
            reader: Reader::default(),
            fonts: Vec::new(),
            definitions: egui::FontDefinitions::default(),
            loaded_fonts: HashSet::new(),
            ui: ui::State::default(),
            status: "Opening your local library…".into(),
            busy: true,
            clock: Instant::now(),
            last_checkpoint: 0.0,
            closing: false,
            allow_close: false,
            failed: false,
        }
    }

    fn now(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }
    fn upsert(&mut self, record: DocumentRecord) {
        if let Some(existing) = self.documents.iter_mut().find(|d| d.id == record.id) {
            *existing = record;
        } else {
            self.documents.push(record);
        }
        self.documents.sort_by(|a, b| {
            b.last_opened_at
                .cmp(&a.last_opened_at)
                .then(b.added_at.cmp(&a.added_at))
        });
    }
}
