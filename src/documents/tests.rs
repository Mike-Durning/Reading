use super::extract;
use crate::test_support;

#[test]
fn epub_uses_spine_order_decodes_paths_and_omits_nonreading_html() {
    let document = extract(&test_support::epub(), "Book.EPUB").unwrap();
    assert_eq!(document.title.as_deref(), Some("Fixture Book"));
    assert_eq!(
        document.text,
        "Chapter one. First paragraph. Chapter two & café."
    );
}

#[test]
fn pdf_pages_are_read_in_order() {
    let document = extract(&test_support::pdf(), "Book.pdf").unwrap();
    assert_eq!(document.text, "First page. Second page.");
}

#[test]
fn text_preserves_punctuation_and_unicode_while_normalizing_whitespace() {
    let document = extract("\u{feff}Café...\n  déjà?! Привет".as_bytes(), "Text.txt").unwrap();
    assert_eq!(document.text, "Café... déjà?! Привет");
}

#[test]
fn unsupported_corrupt_and_empty_documents_report_errors() {
    assert!(extract(b"hello", "Book.docx").is_err());
    assert!(extract(b"bad archive", "Book.epub").is_err());
    assert!(extract(b"not a PDF", "Book.pdf").is_err());
    assert!(extract(b"  \n", "Empty.txt").is_err());
    assert!(extract(&[0xff, 0xfe], "Other encoding.txt").is_err());
}

#[test]
fn epub_paths_cannot_escape_the_archive() {
    assert!(super::epub::resolve("", "../outside").is_err());
    assert!(super::epub::resolve("Book", "../../outside").is_err());
    assert_eq!(
        super::epub::resolve("Book/Text", "../chapter%20one.xhtml").unwrap(),
        "Book/chapter one.xhtml"
    );
}
