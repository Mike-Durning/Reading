use anyhow::{Result, ensure};
use std::io::{Cursor, Read, Write};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

pub(super) fn read_text(path: &std::path::Path) -> Result<String> {
    let mut archive = ZipArchive::new(std::fs::File::open(path)?)?;
    let entry = archive.by_name("text.txt")?;
    ensure!(
        entry.size() <= 128 * 1024 * 1024,
        "Stored text exceeds 128 MiB."
    );
    let mut text = String::new();
    entry
        .take(128 * 1024 * 1024 + 1)
        .read_to_string(&mut text)?;
    Ok(text)
}

pub(super) fn storage_info(path: &std::path::Path) -> Result<(bool, u64)> {
    let file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    let mut archive = ZipArchive::new(file)?;
    let compressed = archive.by_name("text.txt")?.compression() == CompressionMethod::Deflated;
    Ok((compressed, size))
}

pub(super) fn encode(source: &[u8], text: &str, compressed: bool) -> Result<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(if compressed {
        CompressionMethod::Deflated
    } else {
        CompressionMethod::Stored
    });
    archive.start_file("original", options)?;
    archive.write_all(source)?;
    archive.start_file("text.txt", options)?;
    archive.write_all(text.as_bytes())?;
    Ok(archive.finish()?.into_inner())
}

pub(super) fn decode(bytes: &[u8]) -> Result<(Vec<u8>, String)> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut original = Vec::new();
    let mut text = String::new();
    let original_entry = archive.by_name("original")?;
    ensure!(
        original_entry.size() <= 512 * 1024 * 1024,
        "Stored source exceeds 512 MiB."
    );
    original_entry
        .take(512 * 1024 * 1024 + 1)
        .read_to_end(&mut original)?;
    let text_entry = archive.by_name("text.txt")?;
    ensure!(
        text_entry.size() <= 128 * 1024 * 1024,
        "Stored text exceeds 128 MiB."
    );
    text_entry
        .take(128 * 1024 * 1024 + 1)
        .read_to_string(&mut text)?;
    Ok((original, text))
}
