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

impl gpui::Global for Theme {}

impl Theme {
    pub fn load(directory: &Path) -> Self {
        std::fs::read(directory.join("appearance.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(self, directory: &Path) -> anyhow::Result<()> {
        std::fs::create_dir_all(directory)?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        serde_json::to_writer(&mut file, &self)?;
        writeln!(file)?;
        file.persist(directory.join("appearance.json"))?;
        Ok(())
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
