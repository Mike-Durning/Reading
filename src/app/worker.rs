use super::{
    jobs,
    messages::{Event, Job},
};
use crate::{
    library::Library,
    model::{DocumentRecord, Preferences},
};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
};

pub(super) struct Worker {
    sender: Sender<Job>,
    pub receiver: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn start(root: PathBuf, context: egui::Context) -> Self {
        let (sender, jobs) = mpsc::channel();
        let (events, receiver) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let emit = |event| {
                let _ = events.send(event);
                context.request_repaint();
            };
            let library = match Library::new(root) {
                Ok(library) => library,
                Err(error) => {
                    emit(Event::Fatal(format!("{error:#}")));
                    return;
                }
            };
            match library.catalog() {
                Ok((records, mut warnings)) => {
                    let preferences = library.preferences().unwrap_or_else(|error| {
                        warnings.push(format!("Preferences could not be restored: {error:#}"));
                        Preferences::default()
                    });
                    emit(Event::Ready(records, preferences, warnings));
                }
                Err(error) => {
                    emit(Event::Fatal(format!("{error:#}")));
                    return;
                }
            }
            emit(Event::FontCatalog(crate::typography::discover(
                &library.root,
            )));
            for job in jobs {
                match job {
                    Job::Stop => break,
                    Job::Shutdown {
                        record,
                        preferences,
                    } => match save(&library, record.as_deref(), &preferences) {
                        Ok(()) => {
                            emit(Event::ShutdownReady);
                            break;
                        }
                        Err(error) => emit(Event::Error(format!(
                            "Could not save before closing: {error:#}"
                        ))),
                    },
                    job => {
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            jobs::execute(&library, job, &emit)
                        }));
                        match result {
                            Ok(Ok(Some(message))) => emit(Event::Done(message)),
                            Ok(Ok(None)) => {}
                            Ok(Err(error)) => {
                                tracing::error!(error = %error, "Library operation failed");
                                emit(Event::Error(format!("{error:#}")));
                            }
                            Err(_) => emit(Event::Error("Document processing failed unexpectedly; your existing library is unchanged.".into())),
                        }
                    }
                }
            }
        });
        Self {
            sender,
            receiver,
            thread: Some(thread),
        }
    }

    pub fn send(&self, job: Job) -> bool {
        self.sender.send(job).is_ok()
    }
}

pub(super) fn save(
    library: &Library,
    record: Option<&DocumentRecord>,
    prefs: &Preferences,
) -> anyhow::Result<()> {
    if let Some(record) = record {
        library.save(record)?;
    }
    library.save_preferences(prefs)
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.sender.send(Job::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
