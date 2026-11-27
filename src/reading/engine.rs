use super::{Word, timing::word_seconds, words::tokenize};
use crate::model::ReaderSettings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlaybackState {
    Idle,
    Playing,
    Paused,
    Finished,
}

pub(crate) struct Reader {
    pub words: Vec<Word>,
    pub settings: ReaderSettings,
    pub state: PlaybackState,
    pub position: usize,
    pub words_advanced: u64,
    pub active_seconds: f64,
    pub(super) deadline: f64,
    pub(super) word_started: f64,
    pub(super) remaining: f64,
    pub(super) last_tick: f64,
}

impl Default for Reader {
    fn default() -> Self {
        Self::new("", ReaderSettings::default(), 0, false)
    }
}

impl Reader {
    pub fn new(text: &str, mut settings: ReaderSettings, position: usize, finished: bool) -> Self {
        settings.validate();
        let words = tokenize(text);
        let position = position.min(words.len().saturating_sub(1));
        let mut reader = Self {
            words,
            settings,
            position,
            state: if finished {
                PlaybackState::Finished
            } else {
                PlaybackState::Paused
            },
            words_advanced: 0,
            active_seconds: 0.0,
            deadline: 0.0,
            word_started: 0.0,
            remaining: 0.0,
            last_tick: 0.0,
        };
        reader.remaining = reader.duration();
        reader
    }

    pub fn current(&self) -> Option<&Word> {
        self.words.get(self.position)
    }
    pub fn playing(&self) -> bool {
        self.state == PlaybackState::Playing
    }
    pub fn finished(&self) -> bool {
        self.state == PlaybackState::Finished
    }
    pub fn progress(&self) -> f32 {
        if self.finished() {
            1.0
        } else {
            self.position as f32 / self.words.len().max(1) as f32
        }
    }
    pub fn duration(&self) -> f64 {
        let Some(word) = self.current() else {
            return 0.2;
        };
        let mut duration = word_seconds(word, &self.settings);
        let n = self.settings.break_every;
        if n > 0 && (self.position + 1).is_multiple_of(n) && self.position + 1 < self.words.len() {
            duration += self.settings.break_ms as f64 / 1000.0;
        }
        duration
    }

    pub fn tick(&mut self, now: f64) {
        if !self.playing() {
            return;
        }
        let mut end = now;
        while self.playing() && self.deadline <= now + 1e-9 {
            self.words_advanced += 1;
            if self.position + 1 >= self.words.len() {
                end = self.deadline;
                self.state = PlaybackState::Finished;
                self.remaining = 0.0;
            } else {
                self.position += 1;
                self.word_started = self.deadline;
                self.deadline += self.duration();
            }
        }
        self.active_seconds += (end - self.last_tick).max(0.0);
        self.last_tick = now;
    }

    pub fn set_settings(&mut self, mut settings: ReaderSettings, now: f64) {
        self.tick(now);
        let old_duration = self.duration();
        let remaining = if self.playing() {
            self.deadline - now
        } else {
            self.remaining
        };
        settings.validate();
        self.settings = settings;
        self.remaining = self.duration() * (remaining / old_duration).clamp(0.0, 1.0);
        if self.playing() {
            self.deadline = now + self.remaining;
            self.word_started = now - (self.duration() - self.remaining);
        }
    }

    pub fn until_next(&self, now: f64) -> f64 {
        if self.playing() {
            (self.deadline - now).max(0.0)
        } else {
            1.0
        }
    }

    pub fn opacity(&self, now: f64, frame_seconds: f64) -> f32 {
        let dwell = self
            .current()
            .map(|w| word_seconds(w, &self.settings))
            .unwrap_or(0.2);
        if !self.settings.fade || !self.playing() || dwell < frame_seconds * 2.0 {
            return 1.0;
        }
        let fade = (self.settings.fade_ms as f64 / 1000.0).min(dwell * 0.25);
        ((now - self.word_started) / fade).clamp(0.2, 1.0) as f32
    }
}
