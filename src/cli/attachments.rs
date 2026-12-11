use anyhow::{Context, Result, bail, ensure};
use std::path::Path;
use std::process::Command;

pub(super) fn copy(vault: &Path, direction: &str, remote: &str, dry_run: bool) -> Result<()> {
    let (name, folder) = remote
        .split_once(':')
        .context("Expected a configured rclone remote and folder, such as drive:Leafdesk/Files.")?;
    ensure!(
        !name.is_empty()
            && !name.starts_with('-')
            && !name.contains(['/', '\\'])
            && !folder.trim_matches('/').is_empty(),
        "Choose a named rclone remote and a dedicated folder."
    );
    ensure!(matches!(direction, "push" | "pull"), "Choose push or pull.");
    let files = crate::library::capture::folder(&vault, crate::library::capture::FILES);
    if direction == "pull" {
        std::fs::create_dir_all(&files)?;
    } else {
        ensure!(files.is_dir(), "Capture a book before pushing attachments.");
    }
    let mut command = Command::new("rclone");
    command.args(["copy", "--immutable", "--checksum"]);
    if dry_run {
        command.arg("--dry-run");
    }
    if direction == "push" {
        command.arg(&files).arg(remote);
    } else {
        command.arg(remote).arg(&files);
    }
    let status = command
        .status()
        .context("Start rclone. Install rclone and configure your storage remote first.")?;
    if !status.success() {
        bail!("Attachment copy returned {status}. Review rclone’s output before retrying.");
    }
    Ok(())
}
