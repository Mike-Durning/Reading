use super::{PlaybackState, Reader, Word};
use crate::model::{MAX_WPM, ReaderSettings};

fn settings(wpm: u32) -> ReaderSettings {
    ReaderSettings {
        wpm,
        punctuation: false,
        long_word_percent: 0.0,
        fade: false,
        ..Default::default()
    }
}

#[test]
fn full_speed_advances_240_words_per_second_even_with_delayed_frames() {
    let text = vec!["word"; 1000].join(" ");
    let mut reader = Reader::new(&text, settings(MAX_WPM), 0, false);
    reader.play(0.0);
    reader.tick(1.0);
    assert_eq!(reader.position, 240);
    assert_eq!(reader.words_advanced, 240);
    reader.tick(1.5);
    assert_eq!(reader.position, 360);
    assert!((reader.active_seconds - 1.5).abs() < 1e-8);
}

#[test]
fn pauses_preserve_remaining_dwell_without_counting_idle_time() {
    let mut reader = Reader::new("one two three", settings(300), 0, false);
    reader.play(0.0);
    reader.pause(0.1);
    reader.play(10.0);
    reader.tick(10.09);
    assert_eq!(reader.position, 0);
    reader.tick(10.1);
    assert_eq!(reader.position, 1);
    assert_eq!(reader.words_advanced, 1);
    assert!((reader.active_seconds - 0.2).abs() < 1e-8);
}

#[test]
fn periodic_break_is_applied_once_and_not_after_the_final_word() {
    let mut settings = settings(300);
    settings.break_every = 2;
    settings.break_ms = 500;
    let mut reader = Reader::new("one two three four", settings, 0, false);
    reader.play(0.0);
    reader.tick(0.899);
    assert_eq!(reader.position, 1);
    reader.tick(0.9);
    assert_eq!(reader.position, 2);
    reader.tick(1.3);
    assert_eq!(reader.state, PlaybackState::Finished);
    assert_eq!(reader.words_advanced, 4);
    assert!((reader.active_seconds - 1.3).abs() < 1e-8);
}

#[test]
fn completion_keeps_last_word_and_seeks_do_not_inflate_reading_count() {
    let mut reader = Reader::new("one two", settings(300), 0, false);
    reader.seek(1, 0.0);
    assert_eq!(reader.words_advanced, 0);
    reader.play(0.0);
    reader.tick(5.0);
    assert_eq!(reader.state, PlaybackState::Finished);
    assert_eq!(reader.current().unwrap().text, "two");
    assert_eq!(reader.progress(), 1.0);
    assert_eq!(reader.words_advanced, 1);
    assert!((reader.active_seconds - 0.2).abs() < 1e-8);
    reader.restart(10.0);
    assert_eq!(reader.position, 0);
    assert!(reader.playing());
    reader.stop(10.01);
    assert_eq!(reader.progress(), 0.0);
}

#[test]
fn speed_changes_preserve_the_current_words_elapsed_fraction() {
    let mut reader = Reader::new("one two three", settings(300), 0, false);
    reader.play(0.0);
    reader.set_settings(settings(MAX_WPM), 0.1);
    reader.tick(0.102);
    assert_eq!(reader.position, 0);
    reader.tick(0.102084);
    assert_eq!(reader.position, 1);
}

#[test]
fn punctuation_quotes_and_long_words_have_their_configured_delays() {
    let settings = ReaderSettings::default();
    assert!((super::timing::word_seconds(&Word::new("end.”"), &settings) - 0.4).abs() < 1e-8);
    assert!((super::timing::word_seconds(&Word::new("hello,"), &settings) - 0.3).abs() < 1e-8);
    assert!(
        (super::timing::word_seconds(&Word::new("abcdefghijklmn"), &settings) - 0.22).abs() < 1e-8
    );
}

#[test]
fn focal_letters_preserve_graphemes_and_skip_leading_punctuation() {
    assert_eq!(Word::new("\"hello").parts(), ("\"h", "e", "llo"));
    assert_eq!(Word::new("de\u{301}ja").parts(), ("d", "e\u{301}", "ja"));
    assert_eq!(Word::new("Привет").parts(), ("Пр", "и", "вет"));
    assert_eq!(Word::new("👩‍🚀").parts(), ("", "👩‍🚀", ""));
    assert_eq!(
        Word::new("abcdefghijklm").parts(),
        ("abcd", "e", "fghijklm")
    );
    assert_eq!(Word::new("").parts(), ("", "", ""));
}

#[test]
fn boundaries_clamp_to_14400_and_fast_words_remain_opaque() {
    let mut invalid = ReaderSettings {
        wpm: u32::MAX,
        font_size: f32::NAN,
        context_words: 6,
        ..Default::default()
    };
    invalid.validate();
    assert_eq!(invalid.wpm, MAX_WPM);
    assert_eq!(invalid.font_size, 64.0);
    assert_eq!(invalid.context_words, 1);
    let mut reader = Reader::new("one two three", invalid, 0, false);
    reader.play(0.0);
    assert_eq!(reader.opacity(0.0, 1.0 / 60.0), 1.0);
    reader.seek(usize::MAX, 0.0);
    assert_eq!(reader.position, 2);
    assert!(reader.finished());
}
