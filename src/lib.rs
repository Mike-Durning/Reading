mod app;
mod documents;
mod library;
mod model;
mod platform;
mod reading;
#[cfg(test)]
mod test_support;
mod typography;
mod ui;

/// Start the native reading desk. Application data stays inside the repository.
pub fn run() -> anyhow::Result<()> {
    app::run()
}
