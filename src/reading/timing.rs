use super::Word;
use crate::model::ReaderSettings;

pub(super) fn word_seconds(word: &Word, settings: &ReaderSettings) -> f64 {
    let mut seconds = 60.0 / settings.wpm as f64;
    seconds *= 1.0 + settings.long_word_percent / 100.0 * word.letters.saturating_sub(12) as f64;
    if settings.punctuation {
        let last = word
            .text
            .trim_end_matches(['"', '\'', '”', '’', ')', ']', '}']);
        if last.ends_with(['.', '!', '?', ';', ':']) {
            seconds *= settings.punctuation_multiplier;
        } else if last.ends_with(',') {
            seconds *= 1.5;
        }
    }
    seconds
}
