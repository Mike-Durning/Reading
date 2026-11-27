use super::{
    ReadingApp,
    messages::{Event, Job},
};
use crate::{
    model::ReadingSession,
    typography::{FontChoice, LoadedFont},
};

impl ReadingApp {
    pub(super) fn receive(&mut self, context: &egui::Context) {
        while let Ok(event) = self.worker.receiver.try_recv() {
            match event {
                Event::Ready(documents, preferences, warnings) => {
                    self.documents = documents;
                    self.preferences = preferences;
                    self.busy = false;
                    self.status = if warnings.is_empty() {
                        "Your next read starts here.".into()
                    } else {
                        warnings.join(" · ")
                    };
                    if let Some(id) = self.preferences.last_document.clone()
                        && self.documents.iter().any(|d| d.id == id)
                    {
                        self.job(Job::Open(id), "Restoring your last document…");
                    }
                }
                Event::FontCatalog(fonts) => self.fonts = fonts,
                Event::Catalog(documents) => {
                    self.documents = documents;
                    if let Some(active) = self.active.clone() {
                        self.upsert(active);
                    }
                }
                Event::Opened(record, reader) => {
                    if self.active.as_ref().is_some_and(|d| d.id == record.id) {
                        self.ui.dialog = None;
                        continue;
                    }
                    self.checkpoint(true);
                    let mut record = *record;
                    record.last_opened_at = Some(chrono::Utc::now().timestamp_millis());
                    self.session = Some(ReadingSession::new(record.position));
                    self.reader = *reader;
                    self.preferences.last_document = Some(record.id.clone());
                    self.upsert(record.clone());
                    self.active = Some(record);
                    self.ui.dialog = None;
                    self.ui.visibility.reveal(self.now());
                    self.checkpoint(false);
                    let key = self.reader.settings.font.clone();
                    if key.starts_with("asset:") && !self.loaded_fonts.contains(&key) {
                        self.job(Job::RestoreFont(key), "Restoring reading font…");
                    }
                }
                Event::FontLoaded(font) => self.install_font(font, context),
                Event::Compressed(records) => {
                    for record in records {
                        if let Some(active) = &mut self.active
                            && active.id == record.id
                        {
                            active.compressed = record.compressed;
                            active.payload_bytes = record.payload_bytes;
                        }
                        self.upsert(record);
                    }
                    if let Some(active) = self.active.clone() {
                        self.upsert(active);
                    }
                }
                Event::Saved => {
                    if self.status == "Saving progress…" {
                        self.status = "Progress saved locally.".into();
                    }
                }
                Event::Done(message) => {
                    self.busy = false;
                    self.status = message;
                }
                Event::Error(message) => {
                    self.busy = false;
                    self.closing = false;
                    self.status = message;
                    self.ui.visibility.reveal(self.now());
                }
                Event::Fatal(message) => {
                    self.busy = false;
                    self.failed = true;
                    self.status = message;
                }
                Event::ShutdownReady => {
                    self.allow_close = true;
                    context.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn install_font(&mut self, font: LoadedFont, context: &egui::Context) {
        if self.loaded_fonts.insert(font.key.clone()) {
            let mut data = egui::FontData::from_owned(font.bytes);
            data.index = font.face_index;
            self.definitions
                .font_data
                .insert(font.key.clone(), std::sync::Arc::new(data));
            let mut family = vec![font.key.clone()];
            family.extend(
                self.definitions
                    .families
                    .get(&egui::FontFamily::Proportional)
                    .cloned()
                    .unwrap_or_default(),
            );
            self.definitions
                .families
                .insert(egui::FontFamily::Name(font.key.clone().into()), family);
            context.set_fonts(self.definitions.clone());
        }
        if !self.fonts.iter().any(|f| f.key == font.key) {
            let hash = font.key.split(':').nth(1).unwrap_or_default();
            self.fonts.insert(
                2.min(self.fonts.len()),
                FontChoice {
                    key: font.key.clone(),
                    label: font.label.clone(),
                    face_index: font.face_index,
                    path: Some(self.root.join("fonts").join(format!("{hash}.font"))),
                },
            );
        }
        let mut settings = self.reader.settings.clone();
        settings.font = font.key;
        settings.font_label = font.label;
        self.reader.set_settings(settings, self.now());
        self.checkpoint(false);
    }
}
