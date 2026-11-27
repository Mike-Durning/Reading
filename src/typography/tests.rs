use super::{FontChoice, load_choice, restore};
use crate::test_support;

#[test]
fn selected_fonts_are_copied_deduplicated_and_restored_without_the_original() {
    let root = test_support::directory();
    let defaults = egui::FontDefinitions::default();
    let font = defaults.font_data.values().next().unwrap();
    let bytes: &[u8] = font.font.as_ref().as_ref();
    let original = root.path().join("original.ttf");
    std::fs::write(&original, bytes).unwrap();
    let choice = FontChoice {
        key: "test".into(),
        label: "A saved reading font".into(),
        path: Some(original.clone()),
        face_index: 0,
    };
    let first = load_choice(root.path(), &choice).unwrap();
    let second = load_choice(root.path(), &choice).unwrap();
    assert_eq!(first.key, second.key);
    assert_eq!(first.bytes, bytes);
    assert_eq!(
        std::fs::read_dir(root.path().join("fonts"))
            .unwrap()
            .count(),
        2
    );
    std::fs::remove_file(original).unwrap();
    let restored = restore(root.path(), &first.key).unwrap();
    assert_eq!(restored.bytes, bytes);
    assert_eq!(restored.label, choice.label);
    assert!(
        super::discover(root.path())
            .iter()
            .any(|f| f.key == first.key)
    );
}

#[test]
fn invalid_fonts_and_path_like_identifiers_are_rejected() {
    let root = test_support::directory();
    let original = root.path().join("broken.ttf");
    std::fs::write(&original, b"not a font").unwrap();
    let choice = FontChoice {
        key: "broken".into(),
        label: String::new(),
        path: Some(original),
        face_index: 0,
    };
    assert!(load_choice(root.path(), &choice).is_err());
    assert!(restore(root.path(), "asset:../../outside:0").is_err());
}
