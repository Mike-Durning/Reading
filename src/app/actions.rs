use super::{Command, ReadingApp, messages::Job};
use crate::{
    model::{MAX_WPM, MIN_WPM},
    ui::Dialog,
};

impl ReadingApp {
    pub(super) fn job(&mut self, job: Job, message: &str) {
        self.busy = true;
        self.status = message.into();
        if !self.worker.send(job) {
            self.busy = false;
            self.status = "The library worker is unavailable. Restart Reading to retry.".into();
        }
    }

    pub(super) fn command(&mut self, command: Command, context: &egui::Context) {
        let now = self.now();
        match command {
            Command::TogglePlayback => {
                if self.reader.playing() {
                    self.reader.pause(now);
                    self.checkpoint(false);
                } else {
                    self.reader.play(now);
                }
                self.ui.visibility.reveal(now);
            }
            Command::Stop => {
                self.reader.stop(now);
                self.checkpoint(false);
            }
            Command::Restart => {
                self.reader.restart(now);
                self.ui.visibility.reveal(now);
            }
            Command::Step(amount) => {
                self.reader.step(amount, now);
                self.checkpoint(false);
            }
            Command::Seek(position) => {
                self.reader.seek(position, now);
                self.checkpoint(false);
            }
            Command::Jump(value) => self.jump(&value),
            Command::AdjustSpeed(amount) => {
                let mut settings = self.reader.settings.clone();
                settings.wpm = settings
                    .wpm
                    .saturating_add_signed(amount)
                    .clamp(MIN_WPM, MAX_WPM);
                self.reader.set_settings(settings, now);
            }
            Command::Settings(settings) => {
                self.reader.set_settings(settings, now);
            }
            Command::Preferences(preferences) => {
                self.preferences = preferences;
                self.checkpoint(false);
            }
            Command::Save => {
                self.checkpoint(false);
                self.status = "Saving progress…".into();
            }
            Command::Open(id) => {
                if self.active.as_ref().is_some_and(|d| d.id == id) {
                    return;
                }
                self.reader.pause(now);
                self.checkpoint(false);
                self.job(Job::Open(id), "Opening document…");
            }
            Command::Import | Command::ImportPaths(_) => {
                self.reader.pause(now);
                self.checkpoint(false);
                let paths = if let Command::ImportPaths(paths) = command {
                    Some(paths)
                } else {
                    None
                };
                self.job(
                    Job::Import {
                        paths,
                        settings: self.reader.settings.clone(),
                        compressed: self.preferences.compress_new,
                    },
                    "Adding documents…",
                );
            }
            Command::ApplyText(text, title) => self.add_text(text, title),
            Command::Sample => self.add_text(
                include_str!("../../assets/sample.txt").into(),
                "Welcome to Reading".into(),
            ),
            Command::Paste
            | Command::SettingsDialog
            | Command::JumpDialog
            | Command::FontDialog => {
                self.reader.pause(now);
                self.checkpoint(false);
                self.ui.dialog = Some(match command {
                    Command::Paste => Dialog::Paste,
                    Command::SettingsDialog => Dialog::Settings,
                    Command::FontDialog => Dialog::Fonts,
                    _ => Dialog::Jump,
                });
                self.ui.visibility.reveal(now);
            }
            Command::CloseDialog => self.ui.dialog = None,
            Command::Escape => {
                if self.ui.dialog.take().is_none() {
                    self.reader.pause(now);
                    self.checkpoint(false);
                    if self.ui.fullscreen {
                        self.ui.fullscreen = false;
                        context.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                    }
                }
                self.ui.visibility.reveal(now);
            }
            Command::Fullscreen => {
                self.ui.fullscreen = !self.ui.fullscreen;
                context.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.ui.fullscreen));
            }
            Command::Font(choice) => {
                if choice.path.is_none() {
                    let mut settings = self.reader.settings.clone();
                    settings.font = choice.key;
                    settings.font_label = choice.label;
                    self.reader.set_settings(settings, now);
                    self.checkpoint(false);
                } else {
                    self.job(Job::Font(choice), "Loading and saving font…");
                }
            }
            Command::ImportFont => self.job(Job::ImportFont, "Choose a font…"),
            Command::Compress(ids, mode) => {
                self.checkpoint(false);
                self.job(Job::Compress(ids, mode), "Updating document storage…");
            }
        }
    }

    fn add_text(&mut self, text: String, title: String) {
        self.reader.pause(self.now());
        self.checkpoint(false);
        self.job(
            Job::Paste {
                text,
                title,
                settings: self.reader.settings.clone(),
                compressed: self.preferences.compress_new,
            },
            "Saving text to your library…",
        );
    }

    fn jump(&mut self, value: &str) {
        let total = self.reader.words.len();
        let value = value.trim();
        let parsed = if let Some(percent) = value.strip_suffix('%') {
            percent
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|p| p.is_finite())
                .map(|p| (p.clamp(0.0, 100.0) / 100.0 * total as f64).floor() as usize)
        } else {
            value
                .parse::<usize>()
                .ok()
                .map(|n| n.saturating_sub(1).min(total.saturating_sub(1)))
        };
        if let Some(position) = parsed {
            self.reader.seek(position, self.now());
            self.checkpoint(false);
            self.ui.dialog = None;
        } else {
            self.status = "Enter a word number or a percentage, such as 50%.".into();
        }
    }
}
