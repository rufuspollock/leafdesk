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
