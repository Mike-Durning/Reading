use super::{Library, atomic};
use crate::{
    model::{Preferences, ReaderSettings},
    test_support,
};

#[test]
fn compression_metadata_is_reconciled_from_the_committed_archive() {
    let root = test_support::directory();
    let library = Library::new(root.path().join("library")).unwrap();
    let mut record = library
        .import_bytes(
            b"one two three",
            "Book.txt",
            None,
            true,
            ReaderSettings::default(),
        )
        .unwrap()
        .record;
    record.compressed = false;
    record.payload_bytes = 1;
    atomic::write_json(
        &library
            .document_dir(&record.id)
            .unwrap()
            .join("metadata.json"),
        &record,
    )
    .unwrap();
    let recovered = library.read_record(&record.id).unwrap();
    assert!(recovered.compressed);
    assert!(recovered.payload_bytes > 1);
    assert!(!library.compress(&record.id, false).unwrap().compressed);
}

#[test]
fn corrupt_metadata_recovers_the_previous_good_snapshot() {
    let root = test_support::directory();
    let library = Library::new(root.path().join("library")).unwrap();
    let mut record = library
        .import_bytes(
            b"one two three four",
            "Book.txt",
            None,
            true,
            ReaderSettings::default(),
        )
        .unwrap()
        .record;
    record.position = 1;
    library.save(&record).unwrap();
    record.position = 2;
    library.save(&record).unwrap();
    let metadata = library
        .document_dir(&record.id)
        .unwrap()
        .join("metadata.json");
    std::fs::write(&metadata, b"interrupted JSON").unwrap();
    assert_eq!(library.read_record(&record.id).unwrap().position, 1);
    record.position = 3;
    library.save(&record).unwrap();
    assert_eq!(library.open(&record.id).unwrap().record.position, 3);
}

#[test]
fn failed_atomic_write_keeps_the_existing_metadata_unchanged() {
    let root = test_support::directory();
    let path = root.path().join("state.json");
    atomic::write_json(&path, &vec![1, 2]).unwrap();
    std::fs::create_dir(path.with_extension("json.bak")).unwrap();
    assert!(atomic::write_json(&path, &vec![3, 4]).is_err());
    assert_eq!(atomic::read_json::<Vec<u32>>(&path).unwrap(), vec![1, 2]);
}

#[test]
fn incomplete_imports_are_not_published_and_invalid_ids_cannot_escape() {
    let root = test_support::directory();
    let library = Library::new(root.path().join("library")).unwrap();
    std::fs::create_dir_all(library.root.join("documents/.import-interrupted")).unwrap();
    assert!(library.catalog().unwrap().0.is_empty());
    assert!(library.open("../../outside").is_err());
    assert!(
        library
            .import_bytes(
                b"empty invalid archive",
                "bad.epub",
                None,
                true,
                ReaderSettings::default()
            )
            .is_err()
    );
    assert!(library.catalog().unwrap().0.is_empty());
}

#[test]
fn library_lock_prevents_a_second_writer_and_preferences_survive_restart() {
    let root = test_support::directory();
    let location = root.path().join("library");
    let library = Library::new(location.clone()).unwrap();
    assert!(Library::new(location.clone()).is_err());
    let preferences = Preferences {
        compress_new: false,
        auto_hide: false,
        ..Default::default()
    };
    library.save_preferences(&preferences).unwrap();
    drop(library);
    let reopened = Library::new(location).unwrap();
    assert!(!reopened.preferences().unwrap().compress_new);
    assert!(!reopened.preferences().unwrap().auto_hide);
}

#[test]
fn stale_progress_saves_do_not_undo_a_compression_change() {
    let root = test_support::directory();
    let library = Library::new(root.path().join("library")).unwrap();
    let mut record = library
        .import_bytes(
            b"one two three",
            "Book.txt",
            None,
            false,
            ReaderSettings::default(),
        )
        .unwrap()
        .record;
    library.compress(&record.id, true).unwrap();
    record.position = 1;
    library.save(&record).unwrap();
    let restored = library.read_record(&record.id).unwrap();
    assert!(restored.compressed);
    assert_eq!(restored.position, 1);
}
