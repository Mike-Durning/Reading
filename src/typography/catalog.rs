use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub(crate) struct FontChoice {
    pub key: String,
    pub label: String,
    pub path: Option<PathBuf>,
    pub face_index: u32,
}

#[derive(Serialize, Deserialize)]
pub(super) struct FontAsset {
    pub key: String,
    pub label: String,
    pub file: String,
    pub face_index: u32,
}

pub(crate) fn discover(root: &Path) -> Vec<FontChoice> {
    let mut choices = vec![
        FontChoice {
            key: "builtin:mono".into(),
            label: "Monospace".into(),
            path: None,
            face_index: 0,
        },
        FontChoice {
            key: "builtin:sans".into(),
            label: "Sans serif".into(),
            path: None,
            face_index: 0,
        },
    ];
    if let Ok(entries) = std::fs::read_dir(root.join("fonts")) {
        for entry in entries.flatten() {
            if entry.path().extension().is_some_and(|s| s == "json")
                && let Ok(bytes) = std::fs::read(entry.path())
                && let Ok(asset) = serde_json::from_slice::<FontAsset>(&bytes)
            {
                choices.push(FontChoice {
                    key: asset.key,
                    label: asset.label,
                    path: Some(root.join("fonts").join(asset.file)),
                    face_index: asset.face_index,
                });
            }
        }
    }
    let mut database = fontdb::Database::new();
    database.load_system_fonts();
    let mut system: Vec<_> = database
        .faces()
        .filter_map(|face| {
            let fontdb::Source::File(path) = &face.source else {
                return None;
            };
            let family = face
                .families
                .first()
                .map(|(family, _)| family.as_str())
                .unwrap_or("Font");
            Some(FontChoice {
                key: format!("system:{}:{}", path.display(), face.index),
                label: format!("{family} / {}", face.post_script_name),
                path: Some(path.clone()),
                face_index: face.index,
            })
        })
        .collect();
    system.sort_by_cached_key(|face| face.label.to_lowercase());
    choices.extend(system);
    choices
}
