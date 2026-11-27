use super::{Extracted, html};
use anyhow::{Context, Result, bail};
use std::{
    collections::HashMap,
    io::{Cursor, Read},
};

const MAX_SECTION: u64 = 32 * 1024 * 1024;
const MAX_TEXT: usize = 128 * 1024 * 1024;

fn read_entry(archive: &mut zip::ZipArchive<Cursor<&[u8]>>, path: &str) -> Result<String> {
    let entry = archive
        .by_name(path)
        .with_context(|| format!("EPUB section is missing: {path}"))?;
    if entry.size() > MAX_SECTION {
        bail!("EPUB section exceeds the 32 MiB text limit.");
    }
    let mut text = String::new();
    entry.take(MAX_SECTION + 1).read_to_string(&mut text)?;
    if text.len() as u64 > MAX_SECTION {
        bail!("EPUB section is too large.");
    }
    Ok(text)
}

pub(super) fn resolve(base: &str, href: &str) -> Result<String> {
    let decoded = percent_decode(href.split(['#', '?']).next().unwrap_or(""));
    if decoded.starts_with('/') || decoded.contains('\\') {
        bail!("EPUB contains an invalid resource path.");
    }
    let mut pieces: Vec<_> = base.split('/').filter(|s| !s.is_empty()).collect();
    for part in decoded.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if pieces.pop().is_none() {
                    bail!("EPUB path leaves the archive root.");
                }
            }
            _ => pieces.push(part),
        }
    }
    Ok(pieces.join("/"))
}

fn percent_decode(value: &str) -> String {
    let mut output = Vec::new();
    let bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(a), Some(b)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            )
        {
            output.push((a * 16 + b) as u8);
            i += 3;
            continue;
        }
        output.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

pub(super) fn extract(bytes: &[u8]) -> Result<Extracted> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).context("Invalid EPUB archive.")?;
    let container = read_entry(&mut archive, "META-INF/container.xml")?;
    let xml = roxmltree::Document::parse(&container)?;
    let root = xml
        .descendants()
        .find(|n| n.tag_name().name() == "rootfile")
        .and_then(|n| n.attribute("full-path"))
        .context("EPUB has no package document.")?;
    let package_path = resolve("", root)?;
    let package = read_entry(&mut archive, &package_path)?;
    let xml = roxmltree::Document::parse(&package).context("Invalid EPUB package XML.")?;
    let title = xml
        .descendants()
        .find(|n| n.tag_name().name() == "title")
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let resources: HashMap<_, _> = xml
        .descendants()
        .filter(|n| n.tag_name().name() == "item")
        .filter_map(|n| Some((n.attribute("id")?, n.attribute("href")?)))
        .collect();
    let base = package_path
        .rsplit_once('/')
        .map(|(base, _)| base)
        .unwrap_or("");
    let mut text = String::new();
    for item in xml
        .descendants()
        .filter(|n| n.tag_name().name() == "itemref")
    {
        let id = item
            .attribute("idref")
            .context("EPUB spine item has no idref.")?;
        let href = resources
            .get(id)
            .context("EPUB spine refers to an unknown chapter.")?;
        let path = resolve(base, href)?;
        let content = read_entry(&mut archive, &path)?;
        text.push_str(&html::extract_text(&content));
        text.push(' ');
        if text.len() > MAX_TEXT {
            bail!("Extracted EPUB text exceeds 128 MiB.");
        }
    }
    Ok(Extracted { text, title })
}
