use super::{ReadingApp, messages::Job};
use crate::{reading::PlaybackState, ui};

impl ReadingApp {
    fn snapshot(&mut self, close_visit: bool) -> Option<Box<crate::model::DocumentRecord>> {
        let now = self.now();
        self.reader.tick(now);
        let active = self.active.as_mut()?;
        active.position = self.reader.position;
        active.finished = self.reader.finished();
        active.settings = self.reader.settings.clone();
        if let Some(session) = &mut self.session {
            let stamp = chrono::Utc::now().timestamp_millis();
            session.updated_at = stamp;
            session.end_position = self.reader.position;
            session.words_advanced = self.reader.words_advanced;
            session.active_ms = (self.reader.active_seconds * 1000.0).round() as u64;
            if close_visit {
                session.closed_at = Some(stamp);
            }
            if let Some(saved) = active.sessions.iter_mut().find(|s| s.id == session.id) {
                *saved = session.clone();
            } else {
                active.sessions.push(session.clone());
            }
        }
        let record = active.clone();
        self.upsert(record.clone());
        Some(Box::new(record))
    }

    pub(super) fn checkpoint(&mut self, close_visit: bool) {
        if self.failed || self.closing {
            return;
        }
        let record = self.snapshot(close_visit);
        self.worker.send(Job::Save {
            record,
            preferences: self.preferences.clone(),
        });
        self.last_checkpoint = self.now();
    }

    fn close(&mut self, context: &egui::Context) {
        if self.allow_close {
            return;
        }
        context.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        if self.closing {
            return;
        }
        self.reader.pause(self.now());
        if self.failed {
            self.allow_close = true;
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let record = self.snapshot(true);
        self.closing = true;
        self.status = "Saving your place before closing…".into();
        if !self.worker.send(Job::Shutdown {
            record,
            preferences: self.preferences.clone(),
        }) {
            self.closing = false;
            self.allow_close = true;
            context.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for ReadingApp {
    fn logic(&mut self, context: &egui::Context, _: &mut eframe::Frame) {
        self.receive(context);
        let now = self.now();
        if self.reader.playing() && context.input(|i| i.viewport().focused == Some(false)) {
            self.reader.pause(now);
            self.checkpoint(false);
        }
        self.keyboard(context);
        let was_playing = self.reader.playing();
        self.reader.tick(now);
        if (was_playing && self.reader.state == PlaybackState::Finished)
            || (self.reader.playing() && now - self.last_checkpoint >= 5.0)
        {
            self.checkpoint(false);
        }
        if self.reader.playing() {
            let delay = self.reader.until_next(now);
            context.request_repaint_after(std::time::Duration::from_secs_f64(delay.max(0.0001)));
            if self.reader.settings.fade {
                context.request_repaint_after(std::time::Duration::from_millis(16));
            }
        }
    }

    fn ui(&mut self, root: &mut egui::Ui, _: &mut eframe::Frame) {
        let context = root.ctx().clone();
        if context.input(|i| i.viewport().close_requested()) {
            self.close(&context);
        }
        let now = self.now();
        let moved =
            context.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_pressed());
        let hidden = self.ui.visibility.hidden(
            now,
            self.reader.playing(),
            self.ui.dialog.is_some() || context.text_edit_focused() || self.busy || self.closing,
            self.preferences.auto_hide,
            moved,
        );
        let view = ui::View {
            documents: &self.documents,
            active: self.active.as_ref(),
            reader: &self.reader,
            preferences: &self.preferences,
            fonts: &self.fonts,
            status: &self.status,
            busy: self.busy || self.failed || self.closing,
            now,
            frame_seconds: context.input(|i| i.stable_dt as f64).max(1.0 / 240.0),
            font_available: self.reader.settings.font.starts_with("builtin:")
                || self.loaded_fonts.contains(&self.reader.settings.font),
            root: &self.root,
        };
        let commands = ui::render(root, view, &mut self.ui, hidden);
        if !self.closing && !self.failed {
            for command in commands {
                self.command(command, &context);
            }
        }
    }

    fn on_exit(&mut self) {
        if !self.allow_close && !self.failed {
            self.checkpoint(true);
        }
    }
}
