mod epub;
mod html;

use anyhow::{Context, Result, bail};
use html::normalize;

pub(crate) struct Extracted {
    pub text: String,
    pub title: Option<String>,
}

pub(crate) fn extract(bytes: &[u8], name: &str) -> Result<Extracted> {
    let extension = std::path::Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let extracted = match extension.as_str() {
        "pdf" => Extracted {
            text: pdf_extract::extract_text_from_mem_by_pages(bytes)
                .context("Could not extract PDF text. Password-protected PDFs are not supported.")?
                .join(" "),
            title: None,
        },
        "epub" => epub::extract(bytes)?,
        "txt" => Extracted {
            text: std::str::from_utf8(bytes)
                .context("Text files must use UTF-8 encoding.")?
                .trim_start_matches('\u{feff}')
                .to_owned(),
            title: None,
        },
        _ => bail!("Choose a PDF, EPUB, or UTF-8 .txt file."),
    };
    let text = normalize(&extracted.text);
    if text.is_empty() {
        bail!("This document has no extractable text. Scanned PDFs require OCR before import.");
    }
    Ok(Extracted {
        text,
        title: extracted.title,
    })
}

#[cfg(test)]
mod tests;
