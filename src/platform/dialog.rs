use std::path::PathBuf;

pub(crate) fn choose_documents() -> Vec<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Add documents to Reading")
        .add_filter("Reading documents", &["pdf", "epub", "txt"])
        .pick_files()
        .unwrap_or_default()
}

pub(crate) fn choose_font() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Choose a reading font")
        .add_filter("TrueType / OpenType", &["ttf", "otf"])
        .pick_file()
}
