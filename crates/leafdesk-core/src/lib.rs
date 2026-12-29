//! Leafdesk's engine, shared by the desktop app and (in time) the phone app: reading books,
//! the notes format, the library's records and index, storage for book files, and syncing
//! the library repository. Nothing here draws anything.
use std::path::PathBuf;
use std::sync::OnceLock;

pub mod book;
pub mod library;
pub mod notes;
pub mod share;
pub mod storage;
pub mod store;
pub mod sync;

/// Asking for the real path of a file, links followed. Windows' own answer begins `\\?\`, which
/// other programs refuse and nobody wants to read, so it is given in its ordinary form where
/// there is one. Use this rather than `canonicalize`, so paths compare equal everywhere.
pub trait RealPath {
    fn real_path(&self) -> std::io::Result<PathBuf>;
}
impl RealPath for std::path::Path {
    fn real_path(&self) -> std::io::Result<PathBuf> {
        dunce::canonicalize(self)
    }
}

/// A program to run behind the window. On Windows it gets no console of its own, which would
/// otherwise flash up on the screen.
pub fn quiet(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    #[allow(unused_mut)]
    let mut command = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    command
}

/// What this computer is called in things said to the reader.
pub const THIS_COMPUTER: &str = if cfg!(target_os = "macos") {
    "this Mac"
} else {
    "this computer"
};

/// Where the index, caches and preferences live. Set it once, before first use, to use
/// another place (the desktop's `--data-dir`, or the phone app's container).
pub static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn data_dir() -> PathBuf {
    DATA_DIR
        .get_or_init(|| {
            dirs::data_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("Leafdesk")
        })
        .clone()
}
