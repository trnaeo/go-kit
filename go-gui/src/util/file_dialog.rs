use std::path::PathBuf;

/// Opens a native file dialog to pick an SGF file for reading.
pub async fn pick_sgf_open() -> Option<PathBuf> {
    let file = rfd::AsyncFileDialog::new()
        .add_filter("SGF Game File", &["sgf", "SGF"])
        .add_filter("All Files", &["*"])
        .set_title("Open SGF Game File")
        .pick_file()
        .await?;

    Some(file.path().to_path_buf())
}

/// Opens a native file dialog to pick a save destination for an SGF file.
pub async fn pick_sgf_save(default_name: Option<&str>) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .add_filter("SGF Game File", &["sgf"])
        .set_title("Save SGF Game File");

    if let Some(name) = default_name {
        dialog = dialog.set_file_name(name);
    }

    let file = dialog.save_file().await?;
    Some(file.path().to_path_buf())
}

/// Opens a native file dialog to browse for an engine executable binary.
pub async fn pick_engine_executable() -> Option<PathBuf> {
    let file = rfd::AsyncFileDialog::new()
        .set_title("Select Go Engine Executable (KataGo, GNU Go, etc.)")
        .pick_file()
        .await?;

    Some(file.path().to_path_buf())
}
