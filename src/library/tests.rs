use super::{Library, payload};
use crate::{
    model::{ReaderSettings, ReadingSession},
    test_support,
};

#[test]
fn source_copies_survive_original_deletion_and_duplicate_imports() {
    let root = test_support::directory();
    let source = root.path().join("Original.txt");
    std::fs::write(&source, b"one  two\nthree four").unwrap();
    let library = Library::new(root.path().join("library")).unwrap();
    let loaded = library
        .import_path(&source, true, ReaderSettings::default())
        .unwrap();
    let mut record = loaded.record;
    record.position = 2;
    record.settings.wpm = 14_400;
    record.settings.font = "builtin:sans".into();
    library.save(&record).unwrap();
    let duplicate = library
        .import_bytes(
            b"one  two\nthree four",
            "Renamed.txt",
            None,
            false,
            ReaderSettings::default(),
        )
        .unwrap();
    assert_eq!(duplicate.record.id, record.id);
    assert_eq!(duplicate.record.added_at, record.added_at);
    assert_eq!(duplicate.record.position, 2);
    assert_eq!(duplicate.record.settings.wpm, 14_400);
    std::fs::remove_file(source).unwrap();
    drop(library);
    let reopened = Library::new(root.path().join("library")).unwrap();
    assert_eq!(
        reopened.open(&record.id).unwrap().text,
        "one two three four"
    );
    assert_eq!(reopened.catalog().unwrap().0.len(), 1);
}

#[test]
fn compression_round_trip_preserves_sources_text_progress_fonts_and_history() {
    let root = test_support::directory();
    let library = Library::new(root.path().join("library")).unwrap();
    let source = "repeat ".repeat(10_000);
    let document = library
        .import_bytes(
            source.as_bytes(),
            "Book.txt",
            Some("My book"),
            false,
            ReaderSettings::default(),
        )
        .unwrap();
    let mut record = document.record;
    record.position = 9;
    record.settings.font = "builtin:sans".into();
    let mut session = ReadingSession::new(0);
    session.words_advanced = 9;
    session.active_ms = 1800;
    record.sessions.push(session.clone());
    library.save(&record).unwrap();
    let uncompressed_size = record.payload_bytes;
    let compressed = library.compress(&record.id, true).unwrap();
    assert!(compressed.payload_bytes < uncompressed_size / 2);
    let restored = library.compress(&record.id, false).unwrap();
    assert_eq!(restored.position, 9);
    assert_eq!(restored.settings.font, "builtin:sans");
    assert_eq!(restored.sessions[0].id, session.id);
    assert_eq!(restored.sessions[0].words_advanced, 9);
    let archive = std::fs::read(
        library
            .document_dir(&record.id)
            .unwrap()
            .join("payload.zip"),
    )
    .unwrap();
    let (original, text) = payload::decode(&archive).unwrap();
    assert_eq!(original, source.as_bytes());
    assert_eq!(text, source.trim_end());
}

#[test]
fn every_supported_format_gets_a_lossless_local_source_copy() {
    let root = test_support::directory();
    let library = Library::new(root.path().join("library")).unwrap();
    for (name, source) in [
        ("book.epub", test_support::epub()),
        ("book.pdf", test_support::pdf()),
        ("paste.txt", b"my pasted passage".to_vec()),
    ] {
        let doc = library
            .import_bytes(&source, name, None, true, ReaderSettings::default())
            .unwrap();
        let archive = std::fs::read(
            library
                .document_dir(&doc.record.id)
                .unwrap()
                .join("payload.zip"),
        )
        .unwrap();
        assert_eq!(payload::decode(&archive).unwrap().0, source);
        assert!(!library.open(&doc.record.id).unwrap().text.is_empty());
    }
}
