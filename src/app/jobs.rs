use super::{
    messages::{Event, Job},
    worker,
};
use crate::{library::Library, model::LoadedDocument, platform, reading::Reader, typography};
use anyhow::{Result, bail};

fn opened(document: LoadedDocument, emit: &impl Fn(Event)) {
    let record = document.record;
    let reader = Reader::new(
        &document.text,
        record.settings.clone(),
        record.position,
        record.finished,
    );
    emit(Event::Opened(Box::new(record), Box::new(reader)));
}

pub(super) fn execute(
    library: &Library,
    job: Job,
    emit: &impl Fn(Event),
) -> Result<Option<String>> {
    let message = match job {
        Job::Open(id) => {
            opened(library.open(&id)?, emit);
            "Ready to continue.".into()
        }
        Job::Import {
            paths,
            settings,
            compressed,
        } => {
            let paths = paths.unwrap_or_else(platform::choose_documents);
            if paths.is_empty() {
                return Ok(Some("Import cancelled.".into()));
            }
            let mut last = None;
            let mut failures = Vec::new();
            let mut count = 0;
            for path in paths {
                match library.import_path(&path, compressed, settings.clone()) {
                    Ok(document) => {
                        last = Some(document);
                        count += 1;
                    }
                    Err(error) => failures.push(format!(
                        "{}: {error:#}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    )),
                }
            }
            emit(Event::Catalog(library.catalog()?.0));
            if let Some(document) = last {
                opened(document, emit);
            }
            if count == 0 {
                bail!("{}", failures.join("\n"));
            }
            format!("Added {count} document(s). {}", failures.join(" · "))
        }
        Job::Paste {
            text,
            title,
            settings,
            compressed,
        } => {
            let document = library.import_bytes(
                text.as_bytes(),
                "Pasted text.txt",
                Some(&title),
                compressed,
                settings,
            )?;
            emit(Event::Catalog(library.catalog()?.0));
            opened(document, emit);
            "Text added to your library.".into()
        }
        Job::Font(choice) => {
            emit(Event::FontLoaded(typography::load_choice(
                &library.root,
                &choice,
            )?));
            "Font ready. A local copy is saved.".into()
        }
        Job::RestoreFont(key) => {
            emit(Event::FontLoaded(typography::restore(&library.root, &key)?));
            "Saved font restored.".into()
        }
        Job::ImportFont => {
            let Some(path) = platform::choose_font() else {
                return Ok(Some("Font import cancelled.".into()));
            };
            let choice = typography::FontChoice {
                key: String::new(),
                label: String::new(),
                path: Some(path),
                face_index: 0,
            };
            emit(Event::FontLoaded(typography::load_choice(
                &library.root,
                &choice,
            )?));
            "Custom font copied into your library.".into()
        }
        Job::Compress(ids, compressed) => {
            let mut updated = Vec::new();
            let mut failures = Vec::new();
            for id in ids {
                match library.compress(&id, compressed) {
                    Ok(record) => updated.push(record),
                    Err(error) => failures.push(format!("{error:#}")),
                }
            }
            let count = updated.len();
            emit(Event::Compressed(updated));
            format!(
                "Updated storage for {count} document(s). {}",
                failures.join(" · ")
            )
        }
        Job::Save {
            record,
            preferences,
        } => {
            worker::save(library, record.as_deref(), &preferences)?;
            emit(Event::Saved);
            return Ok(None);
        }
        Job::Stop | Job::Shutdown { .. } => unreachable!(),
    };
    Ok(Some(message))
}
