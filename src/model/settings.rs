use serde::{Deserialize, Serialize};

pub(crate) const MIN_WPM: u32 = 50;
pub(crate) const MAX_WPM: u32 = 14_400;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub(crate) struct ReaderSettings {
    pub wpm: u32,
    pub font: String,
    pub font_label: String,
    pub font_size: f32,
    pub context_words: usize,
    pub fade: bool,
    pub fade_ms: u32,
    pub punctuation: bool,
    pub punctuation_multiplier: f64,
    pub long_word_percent: f64,
    pub break_every: usize,
    pub break_ms: u32,
}

impl Default for ReaderSettings {
    fn default() -> Self {
        Self {
            wpm: 300,
            font: "builtin:mono".into(),
            font_label: "Monospace".into(),
            font_size: 64.0,
            context_words: 1,
            fade: true,
            fade_ms: 150,
            punctuation: true,
            punctuation_multiplier: 2.0,
            long_word_percent: 5.0,
            break_every: 0,
            break_ms: 500,
        }
    }
}

impl ReaderSettings {
    pub fn validate(&mut self) {
        self.wpm = self.wpm.clamp(MIN_WPM, MAX_WPM);
        self.font_size = if self.font_size.is_finite() {
            self.font_size.clamp(18.0, 160.0)
        } else {
            64.0
        };
        self.context_words = match self.context_words {
            3 | 5 | 7 => self.context_words,
            _ => 1,
        };
        self.fade_ms = self.fade_ms.clamp(50, 300);
        self.punctuation_multiplier = if self.punctuation_multiplier.is_finite() {
            self.punctuation_multiplier.clamp(1.0, 4.0)
        } else {
            2.0
        };
        self.long_word_percent = if self.long_word_percent.is_finite() {
            self.long_word_percent.clamp(0.0, 50.0)
        } else {
            5.0
        };
        self.break_every = self.break_every.min(10_000);
        self.break_ms = self.break_ms.clamp(100, 2_000);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub schema_version: u32,
    pub auto_hide: bool,
    pub compress_new: bool,
    pub last_document: Option<String>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            schema_version: 1,
            auto_hide: true,
            compress_new: true,
            last_document: None,
        }
    }
}
