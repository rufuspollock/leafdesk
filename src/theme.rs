//! Appearance is an app preference. A library can travel between differently themed Macs.
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    DataDeck,
    #[default]
    Serif,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReadingSize(pub u8);

impl gpui::Global for ReadingSize {}

impl ReadingSize {
    pub const DEFAULT: u8 = 21;
    pub const MIN: u8 = 15;
    pub const MAX: u8 = 34;

    pub fn load(directory: &Path) -> Self {
        let saved = std::fs::read(directory.join("reading-size.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<u8>(&bytes).ok());
        Self(saved.unwrap_or(Self::DEFAULT).clamp(Self::MIN, Self::MAX))
    }

    pub fn adjusted(self, steps: i8) -> Self {
        Self(
            self.0
                .saturating_add_signed(steps)
                .clamp(Self::MIN, Self::MAX),
        )
    }

    pub fn save(self, directory: &Path) -> anyhow::Result<()> {
        save_value(directory, "reading-size.json", &self.0)
    }
}

fn save_value(directory: &Path, filename: &str, value: &impl Serialize) -> anyhow::Result<()> {
    std::fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer(&mut file, value)?;
    writeln!(file)?;
    file.persist(directory.join(filename))?;
    Ok(())
}

impl gpui::Global for Theme {}

impl Theme {
    pub fn load(directory: &Path) -> Self {
        std::fs::read(directory.join("appearance.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(self, directory: &Path) -> anyhow::Result<()> {
        save_value(directory, "appearance.json", &self)
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::Serif => Palette {
                paper: 0xfcfbf8,
                rail: 0xf8f7f1,
                ink: 0x26241f,
                muted: 0x696b61,
                rule: 0xdedbd4,
                hover: 0xf2eee6,
                accent: 0x9b461a,
                heading: "Georgia",
            },
            Self::DataDeck => Palette {
                paper: 0xffffff,
                rail: 0xffffff,
                ink: 0x151515,
                muted: 0x595959,
                rule: 0xdedede,
                hover: 0xfff7ed,
                accent: 0xb8410c,
                heading: "IBM Plex Sans",
            },
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub paper: u32,
    pub rail: u32,
    pub ink: u32,
    pub muted: u32,
    pub rule: u32,
    pub hover: u32,
    pub accent: u32,
    pub heading: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reading_size_is_bounded_and_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        let initial = ReadingSize::load(dir.path());
        assert_eq!(initial.0, 21);
        assert_eq!(initial.adjusted(-100).0, ReadingSize::MIN);
        assert_eq!(initial.adjusted(100).0, ReadingSize::MAX);
        initial.adjusted(3).save(dir.path()).unwrap();
        assert_eq!(ReadingSize::load(dir.path()).0, 24);
    }

    #[test]
    fn appearance_is_local_and_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Theme::load(dir.path()), Theme::Serif);
        Theme::DataDeck.save(dir.path()).unwrap();
        assert_eq!(Theme::load(dir.path()), Theme::DataDeck);
        Theme::Serif.save(dir.path()).unwrap();
        assert_eq!(Theme::load(dir.path()), Theme::Serif);
        std::fs::write(dir.path().join("appearance.json"), b"bad").unwrap();
        assert_eq!(Theme::load(dir.path()), Theme::Serif);
    }
}
