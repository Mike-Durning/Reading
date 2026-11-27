mod dialog;
pub(crate) use dialog::{choose_documents, choose_font};

pub(crate) fn library_root() -> anyhow::Result<std::path::PathBuf> {
    let mut arguments = std::env::args_os().skip(1);
    let mut root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".local/library");
    while let Some(argument) = arguments.next() {
        if argument == "--library-dir" {
            root = arguments
                .next()
                .map(std::path::PathBuf::from)
                .ok_or_else(|| anyhow::anyhow!("--library-dir requires a directory path."))?;
            anyhow::ensure!(
                root.is_absolute(),
                "--library-dir must be an absolute path."
            );
        } else {
            anyhow::bail!("Unknown argument. Supported option: --library-dir <absolute directory>");
        }
    }
    Ok(root)
}
