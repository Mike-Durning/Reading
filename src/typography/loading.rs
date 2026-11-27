use super::{FontChoice, catalog::FontAsset};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::path::Path;

pub(crate) struct LoadedFont {
    pub key: String,
    pub label: String,
    pub bytes: Vec<u8>,
    pub face_index: u32,
}

fn validate(bytes: &[u8], index: u32) -> Result<String> {
    let mut database = fontdb::Database::new();
    database.load_font_data(bytes.to_vec());
    let face = database
        .faces()
        .find(|face| face.index == index)
        .context("This file does not contain a supported TrueType/OpenType font face.")?;
    Ok(face
        .families
        .first()
        .map(|(name, _)| name.clone())
        .unwrap_or_else(|| face.post_script_name.clone()))
}

fn persist(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut staging =
        tempfile::NamedTempFile::new_in(path.parent().context("Missing font directory.")?)?;
    staging.write_all(bytes)?;
    staging.as_file().sync_all()?;
    staging.persist(path).map_err(|e| e.error)?;
    Ok(())
}

pub(crate) fn load_choice(root: &Path, choice: &FontChoice) -> Result<LoadedFont> {
    let path = choice.path.as_ref().context("Choose an external font.")?;
    ensure!(
        std::fs::metadata(path)?.len() <= 64 * 1024 * 1024,
        "Font exceeds 64 MiB."
    );
    let bytes = std::fs::read(path).context("Could not read selected font.")?;
    let family = validate(&bytes, choice.face_index)?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let key = format!("asset:{hash}:{}", choice.face_index);
    let file = format!("{hash}.font");
    let directory = root.join("fonts");
    std::fs::create_dir_all(&directory)?;
    if !directory.join(&file).exists() {
        persist(&directory.join(&file), &bytes)?;
    }
    let label = if choice.label.is_empty() {
        family
    } else {
        choice.label.clone()
    };
    let asset = FontAsset {
        key: key.clone(),
        label: label.clone(),
        file,
        face_index: choice.face_index,
    };
    persist(
        &directory.join(format!("{hash}-{}.json", choice.face_index)),
        &serde_json::to_vec_pretty(&asset)?,
    )?;
    Ok(LoadedFont {
        key,
        label,
        bytes,
        face_index: choice.face_index,
    })
}

pub(crate) fn restore(root: &Path, key: &str) -> Result<LoadedFont> {
    let parts: Vec<_> = key.split(':').collect();
    ensure!(
        parts.len() == 3
            && parts[0] == "asset"
            && parts[1].len() == 64
            && parts[1].bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid saved font identifier."
    );
    let index: u32 = parts[2].parse()?;
    let descriptor = root
        .join("fonts")
        .join(format!("{}-{index}.json", parts[1]));
    let asset: FontAsset = serde_json::from_slice(&std::fs::read(descriptor)?)?;
    let bytes = std::fs::read(root.join("fonts").join(format!("{}.font", parts[1])))
        .context("Saved font copy is missing. Choose another font.")?;
    ensure!(
        format!("{:x}", Sha256::digest(&bytes)) == parts[1],
        "Saved font failed its integrity check."
    );
    validate(&bytes, index)?;
    Ok(LoadedFont {
        key: key.into(),
        label: asset.label,
        bytes,
        face_index: index,
    })
}
