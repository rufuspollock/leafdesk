//! A theme is a list of tokens in a small text file: colours, two typefaces, three radii, the
//! note style and the colour of the reader's mark. Layout never changes with a theme.
//! Appearance is an app preference. A library can travel between differently themed Macs.
use gpui::SharedString;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;

pub const MARGIN: &str = include_str!("../assets/themes/margin.theme");
pub const MONO: &str = include_str!("../assets/themes/mono.theme");
pub const WARM: &str = include_str!("../assets/themes/warm.theme");
pub const TUFTE: &str = include_str!("../assets/themes/tufte.theme");
const BUILT_IN: [(&str, &str); 4] = [
    ("margin", MARGIN),
    ("tufte", TUFTE),
    ("warm", WARM),
    ("mono", MONO),
];
/// Earlier versions of the built-in themes. A copy on disk that still matches one was never
/// edited, so it is brought up to date rather than left behind.
const PREVIOUS: [(&str, &str); 7] = [
    (
        "margin",
        include_str!("../assets/themes/previous/margin-1.theme"),
    ),
    (
        "margin",
        include_str!("../assets/themes/previous/margin-2.theme"),
    ),
    (
        "margin",
        include_str!("../assets/themes/previous/margin-3.theme"),
    ),
    (
        "margin",
        include_str!("../assets/themes/previous/margin-4.theme"),
    ),
    (
        "margin",
        include_str!("../assets/themes/previous/margin-5.theme"),
    ),
    (
        "margin",
        include_str!("../assets/themes/previous/margin-6.theme"),
    ),
    (
        "mono",
        include_str!("../assets/themes/previous/mono-1.theme"),
    ),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Colors {
    pub paper: u32,
    pub desk: u32,
    pub side: u32,
    pub print: u32,
    pub quiet: u32,
    pub faint: u32,
    pub rule: u32,
    pub ink: u32,
    pub tick: u32,
    pub wash: u32,
    pub wash_soft: u32,
    pub select: u32,
    pub warn: u32,
    pub stop: u32,
}

impl Colors {
    fn set(&mut self, key: &str, value: u32) -> bool {
        let slot = match key {
            "paper" => &mut self.paper,
            "desk" => &mut self.desk,
            "side" => &mut self.side,
            "print" => &mut self.print,
            "quiet" => &mut self.quiet,
            "faint" => &mut self.faint,
            "rule" => &mut self.rule,
            "ink" => &mut self.ink,
            "tick" => &mut self.tick,
            "wash" => &mut self.wash,
            "wash-soft" => &mut self.wash_soft,
            "select" => &mut self.select,
            "warn" => &mut self.warn,
            "stop" => &mut self.stop,
            _ => return false,
        };
        *slot = value;
        true
    }
    fn pairs(&self) -> [(&'static str, u32); 14] {
        [
            ("paper", self.paper),
            ("desk", self.desk),
            ("side", self.side),
            ("print", self.print),
            ("quiet", self.quiet),
            ("faint", self.faint),
            ("rule", self.rule),
            ("ink", self.ink),
            ("tick", self.tick),
            ("wash", self.wash),
            ("wash-soft", self.wash_soft),
            ("select", self.select),
            ("warn", self.warn),
            ("stop", self.stop),
        ]
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Theme {
    /// The file name without `.theme`; what the preference stores.
    pub id: String,
    pub name: SharedString,
    pub read: SharedString,
    pub ui: SharedString,
    pub note_italic: bool,
    /// Notes are set in the interface face instead of the reading face.
    pub note_ui: bool,
    pub r_control: f32,
    pub r_pop: f32,
    pub r_cover: f32,
    /// Floating things sit on a shadow; otherwise inside a 1 px outline.
    pub shadow: bool,
    pub ui_scale: f32,
    pub title_weight: f32,
    pub heading_weight: f32,
    pub light: Colors,
    pub dark: Colors,
    /// CSS for the reading page: everything after a `[css]` line. Styling only; the window
    /// around the page takes the colours above.
    pub css: String,
}

fn hex(value: &str) -> Option<u32> {
    let digits = value.strip_prefix('#')?;
    (digits.len() == 6)
        .then(|| u32::from_str_radix(digits, 16).ok())
        .flatten()
}

impl Theme {
    fn base() -> Self {
        Self::parse_over(None, "margin", MARGIN)
    }

    /// Reads a theme file. Anything missing or unreadable keeps Margin's value, so a theme
    /// can be three lines long and a typo cannot break a screen.
    pub fn parse(id: &str, source: &str) -> Self {
        Self::parse_over(Some(Self::base()), id, source)
    }

    fn parse_over(base: Option<Self>, id: &str, source: &str) -> Self {
        let blank = Colors {
            paper: 0xffffff,
            desk: 0xf4f4f4,
            side: 0xffffff,
            print: 0,
            quiet: 0x555555,
            faint: 0x808080,
            rule: 0xdddddd,
            ink: 0x1f3fa8,
            tick: 0x808288,
            wash: 0xfadf62,
            wash_soft: 0xeef1fb,
            select: 0xb9c8f5,
            warn: 0x8a5a00,
            stop: 0xa1271a,
        };
        let mut theme = base.unwrap_or(Self {
            id: String::new(),
            name: id.to_owned().into(),
            read: "Literata".into(),
            ui: "Source Sans 3".into(),
            note_italic: false,
            note_ui: false,
            r_control: 2.,
            r_pop: 4.,
            r_cover: 1.,
            shadow: true,
            ui_scale: 1.,
            title_weight: 400.,
            heading_weight: 500.,
            light: blank,
            dark: blank,
            css: String::new(),
        });
        theme.id = id.to_owned();
        theme.name = id.to_owned().into();
        theme.css = String::new();
        let mut section = "";
        let mut lines = source.trim_start_matches('\u{feff}').lines();
        while let Some(raw) = lines.next() {
            let line = raw.trim();
            let css = line
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .is_some_and(|s| s.trim().eq_ignore_ascii_case("css"));
            if css {
                theme.css = lines.collect::<Vec<_>>().join("\n").trim().to_owned();
                break;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = match name.trim().to_ascii_lowercase().as_str() {
                    "light" => "light",
                    "dark" => "dark",
                    _ => "?",
                };
                continue;
            }
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            let number = value.parse::<f32>().ok().filter(|n| n.is_finite());
            match section {
                "light" | "dark" => {
                    if let Some(color) = hex(value) {
                        let set = if section == "light" {
                            &mut theme.light
                        } else {
                            &mut theme.dark
                        };
                        set.set(key, color);
                    }
                }
                "" => match key {
                    "name" if !value.is_empty() => theme.name = value.to_owned().into(),
                    "read" if !value.is_empty() => theme.read = value.to_owned().into(),
                    "ui" if !value.is_empty() => theme.ui = value.to_owned().into(),
                    "note-style" => theme.note_italic = value == "italic",
                    "note-face" => theme.note_ui = value == "ui",
                    "float" => theme.shadow = value != "outline",
                    "r-control" => theme.r_control = number.unwrap_or(2.).clamp(0., 12.),
                    "r-pop" => theme.r_pop = number.unwrap_or(4.).clamp(0., 16.),
                    "r-cover" => theme.r_cover = number.unwrap_or(1.).clamp(0., 8.),
                    "ui-scale" => theme.ui_scale = number.unwrap_or(1.).clamp(0.8, 1.2),
                    "title-weight" => theme.title_weight = number.unwrap_or(400.).clamp(100., 900.),
                    "heading-weight" => {
                        theme.heading_weight = number.unwrap_or(500.).clamp(100., 900.)
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        theme
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Follow the system's light or dark setting.
    #[default]
    Auto,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize, Default)]
struct Preference {
    theme: String,
    #[serde(default)]
    mode: Mode,
}

/// The themes on this Mac, which one is chosen, and light or dark.
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    pub themes: Vec<Theme>,
    pub current: usize,
    pub mode: Mode,
    pub system_dark: bool,
}

impl gpui::Global for Look {}

/// The typeface to draw with for one a theme names. The default theme uses two that only a Mac
/// has; elsewhere the bundled faces stand in, so every machine shows a face we chose.
pub fn available(face: &SharedString) -> SharedString {
    match face.as_ref() {
        "New York" if !cfg!(target_os = "macos") => "Literata".into(),
        ".SystemUIFont" if !cfg!(target_os = "macos") => "Source Sans 3".into(),
        _ => face.clone(),
    }
}

impl Look {
    /// Writes the two built-in themes into `themes/` the first time, so there is a file to
    /// copy, then reads every `.theme` file there. Built-ins always come first.
    pub fn load(directory: &Path) -> Self {
        let folder = directory.join("themes");
        let _ = std::fs::create_dir_all(&folder);
        for (id, source) in BUILT_IN {
            let path = folder.join(format!("{id}.theme"));
            let unedited = std::fs::read_to_string(&path)
                .is_ok_and(|old| PREVIOUS.iter().any(|(p, s)| *p == id && *s == old));
            if !path.exists() || unedited {
                let _ = std::fs::write(path, source);
            }
        }
        let mut themes: Vec<Theme> = BUILT_IN
            .iter()
            .map(|(id, source)| {
                let edited = std::fs::read_to_string(folder.join(format!("{id}.theme")));
                Theme::parse(id, edited.as_deref().unwrap_or(source))
            })
            .collect();
        let mut extra = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p.extension().is_some_and(|e| e == "theme"))
            .collect::<Vec<_>>();
        extra.sort();
        for path in extra {
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if BUILT_IN.iter().any(|(built, _)| *built == id) {
                continue;
            }
            if let Ok(source) = std::fs::read_to_string(&path) {
                themes.push(Theme::parse(id, &source));
            }
        }
        let saved = std::fs::read(directory.join("appearance.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Preference>(&bytes).ok())
            .unwrap_or_default();
        Self {
            current: themes.iter().position(|t| t.id == saved.theme).unwrap_or(0),
            themes,
            mode: saved.mode,
            system_dark: false,
        }
    }

    pub fn save(&self, directory: &Path) -> anyhow::Result<()> {
        save_value(
            directory,
            "appearance.json",
            &Preference {
                theme: self.theme().id.clone(),
                mode: self.mode,
            },
        )
    }

    /// Copies a theme file someone gave you into `themes/` and returns its id. A file named
    /// like one already there, with different contents, is kept under a new name, so an
    /// install never overwrites a built-in theme or one you made.
    pub fn install(directory: &Path, file: &Path) -> anyhow::Result<String> {
        let source = std::fs::read_to_string(file)
            .map_err(|e| anyhow::anyhow!("Couldn’t read {}: {e}", file.display()))?;
        // A browser may save a download as `name.theme.txt`.
        let file_name = file.file_name().and_then(|s| s.to_str()).unwrap_or("theme");
        let lower = file_name.to_lowercase();
        let stem = lower
            .strip_suffix(".txt")
            .unwrap_or(&lower)
            .strip_suffix(".theme")
            .unwrap_or(&lower)
            .to_owned();
        let mut base: String = stem
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_owned();
        if base.is_empty() {
            base = "theme".into();
        }
        let folder = directory.join("themes");
        std::fs::create_dir_all(&folder)?;
        let name = Theme::parse(&base, &source).name;
        let mut id = base.clone();
        for n in 2.. {
            let path = folder.join(format!("{id}.theme"));
            let taken = BUILT_IN.iter().any(|(built, _)| *built == id);
            match std::fs::read_to_string(&path) {
                Ok(old) if old == source => return Ok(id),
                // A new version of a theme you installed before replaces it.
                Ok(old) if !taken && Theme::parse(&id, &old).name == name => {
                    std::fs::write(&path, &source)?;
                    return Ok(id);
                }
                Err(_) if !taken => {
                    std::fs::write(&path, &source)?;
                    return Ok(id);
                }
                _ => id = format!("{base}-{n}"),
            }
        }
        unreachable!()
    }

    /// Reads the themes folder again and chooses `id`, keeping light or dark as it was.
    pub fn reload_choosing(&self, directory: &Path, id: &str) -> Self {
        let mut look = Self::load(directory);
        look.mode = self.mode;
        look.system_dark = self.system_dark;
        if let Some(at) = look.themes.iter().position(|t| t.id == id) {
            look.current = at;
        }
        look
    }

    pub fn theme(&self) -> &Theme {
        &self.themes[self.current]
    }
    pub fn dark(&self) -> bool {
        match self.mode {
            Mode::Auto => self.system_dark,
            Mode::Light => false,
            Mode::Dark => true,
        }
    }
    /// Turns the page to the other of light and dark. When that is what the Mac shows, the
    /// app goes back to following it, so switching twice never leaves a setting behind.
    pub fn switch_mode(&mut self) {
        let dark = !self.dark();
        self.mode = match (dark == self.system_dark, dark) {
            (true, _) => Mode::Auto,
            (false, true) => Mode::Dark,
            (false, false) => Mode::Light,
        };
    }
    pub fn colors(&self) -> Colors {
        if self.dark() {
            self.theme().dark
        } else {
            self.theme().light
        }
    }

    /// Everything the reading page needs, as CSS custom properties.
    pub fn page(&self) -> serde_json::Value {
        let theme = self.theme();
        let mut vars = serde_json::Map::new();
        for (key, value) in self.colors().pairs() {
            vars.insert(format!("--{key}"), format!("#{value:06x}").into());
        }
        for (key, value) in [
            ("--wash-light", theme.light.wash),
            ("--select-light", theme.light.select),
        ] {
            vars.insert(key.into(), format!("#{value:06x}").into());
        }
        let face = |name: &SharedString| format!("\"{}\"", name.replace(['"', '\\', ';'], ""));
        let read = format!("{},Georgia,serif", face(&available(&theme.read)));
        let ui = format!("{},-apple-system,sans-serif", face(&available(&theme.ui)));
        vars.insert(
            "--note-face".into(),
            if theme.note_ui { &ui } else { &read }.clone().into(),
        );
        vars.insert("--read".into(), read.into());
        vars.insert("--ui".into(), ui.into());
        vars.insert(
            "--note-style".into(),
            if theme.note_italic {
                "italic"
            } else {
                "normal"
            }
            .into(),
        );
        vars.insert(
            "--note-size".into(),
            if theme.note_ui { "12px" } else { "12.5px" }.into(),
        );
        // A theme that outlines instead of shading draws the reader's tick solid too.
        vars.insert(
            "--tick-weight".into(),
            if theme.shadow { "1px" } else { "2px" }.into(),
        );
        vars.insert(
            "--tick-alpha".into(),
            if theme.shadow { "0.6" } else { "1" }.into(),
        );
        for (key, value) in [
            ("--r-control", theme.r_control),
            ("--r-pop", theme.r_pop),
            ("--r-cover", theme.r_cover),
        ] {
            vars.insert(key.into(), format!("{value}px").into());
        }
        vars.insert("--ui-scale".into(), theme.ui_scale.to_string().into());
        vars.insert(
            "--heading-weight".into(),
            theme.heading_weight.to_string().into(),
        );
        let lift = match (theme.shadow, self.dark()) {
            (false, _) => "0 0 0 1px var(--print)",
            (true, false) => "0 1px 2px rgba(22,23,26,.08),0 10px 32px rgba(22,23,26,.14)",
            (true, true) => "0 1px 2px rgba(0,0,0,.5),0 10px 32px rgba(0,0,0,.6)",
        };
        vars.insert("--lift".into(), lift.into());
        serde_json::json!({
            "vars": vars,
            "dark": self.dark(),
            "theme": theme.id,
            "css": theme.css,
            // Each theme's own page, so the Aa panel can show it as a tile in its colours.
            "themes": self.themes.iter().map(|t| {
                let c = if self.dark() { t.dark } else { t.light };
                serde_json::json!({
                    "id": t.id,
                    "name": t.name.as_ref(),
                    "paper": format!("#{:06x}", c.paper),
                    "print": format!("#{:06x}", c.print),
                    "read": face(&t.read),
                })
            }).collect::<Vec<_>>(),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReadingSize(pub u8);

impl gpui::Global for ReadingSize {}

impl ReadingSize {
    pub const DEFAULT: u8 = 18;
    pub const MIN: u8 = 15;
    pub const MAX: u8 = 24;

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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reading_size_is_bounded_and_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        let initial = ReadingSize::load(dir.path());
        assert_eq!(initial.0, 18);
        assert_eq!(initial.adjusted(-100).0, ReadingSize::MIN);
        assert_eq!(initial.adjusted(100).0, ReadingSize::MAX);
        initial.adjusted(3).save(dir.path()).unwrap();
        assert_eq!(ReadingSize::load(dir.path()).0, 21);
    }

    #[test]
    fn built_in_themes_match_the_design_tokens() {
        let margin = Theme::parse("margin", MARGIN);
        assert_eq!(margin.name.as_ref(), "Margin");
        assert_eq!(margin.read.as_ref(), "New York");
        assert_eq!(margin.ui.as_ref(), ".SystemUIFont");
        assert_eq!(margin.light.paper, 0xffffff);
        assert_eq!(margin.light.ink, 0x1f3fa8);
        assert_eq!(margin.dark.ink, 0x9db2ff);
        assert_eq!(
            (margin.r_control, margin.r_pop, margin.r_cover),
            (6., 10., 2.)
        );
        assert!(!margin.note_italic && margin.shadow && !margin.note_ui);
        let mono = Theme::parse("mono", MONO);
        assert_eq!(mono.ui.as_ref(), "IBM Plex Mono");
        assert_eq!(mono.read.as_ref(), "iA Writer Quattro S");
        assert_eq!(mono.light.wash, 0xffef9f);
        assert_eq!(mono.light.tick, 0xe0b400);
        assert_eq!(mono.r_control, 0.);
        assert!(!mono.note_italic && !mono.shadow && !mono.note_ui);
        // The reader's colour is never the label colour's job in Margin.
        assert_ne!(margin.light.ink, margin.light.print);
    }

    #[test]
    fn an_unedited_copy_of_an_older_built_in_theme_is_updated() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("themes")).unwrap();
        std::fs::write(dir.path().join("themes/margin.theme"), PREVIOUS[4].1).unwrap();
        std::fs::write(dir.path().join("themes/mono.theme"), "name: Mine\n").unwrap();
        let look = Look::load(dir.path());
        assert_eq!(look.themes[0].light.wash, 0xfbe27a);
        assert!(!look.themes[0].note_italic);
        assert_eq!(look.themes[0].light.tick, 0xaeaeb2);
        // An edited copy is the reader's own and stays as it is.
        assert_eq!(look.themes[3].name.as_ref(), "Mine");
    }

    #[test]
    fn an_unedited_copy_of_the_first_mono_becomes_the_new_mono() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("themes")).unwrap();
        std::fs::write(dir.path().join("themes/mono.theme"), PREVIOUS[6].1).unwrap();
        let look = Look::load(dir.path());
        let mono = look.themes.iter().find(|t| t.id == "mono").unwrap();
        assert_eq!(mono.read.as_ref(), "iA Writer Quattro S");
    }

    #[test]
    fn every_built_in_theme_uses_bundled_faces_and_keeps_contrast() {
        for (id, source) in BUILT_IN {
            let theme = Theme::parse(id, source);
            for face in [&theme.read, &theme.ui] {
                // New York and the system face come with every Mac; anything else is bundled.
                let on_every_mac = ["New York", ".SystemUIFont"].contains(&face.as_ref());
                assert!(
                    on_every_mac
                        || crate::reader::FACES
                            .iter()
                            .any(|(family, ..)| *family == face.as_ref()),
                    "{id}: {face} is not bundled"
                );
            }
        }
        let tufte = Theme::parse("tufte", TUFTE);
        assert_eq!(tufte.name.as_ref(), "Tufte");
        assert_eq!((tufte.light.paper, tufte.light.print), (0xfffff8, 0x111111));
        assert!(tufte.css.contains("small-caps"));
    }

    #[test]
    fn a_short_or_broken_theme_file_keeps_margin_values() {
        let theme = Theme::parse(
            "mine",
            "name: Mine\n[light]\nink: #AA0000\nwash: nonsense\n",
        );
        assert_eq!(theme.name.as_ref(), "Mine");
        assert_eq!(theme.light.ink, 0xaa0000);
        assert_eq!(theme.light.wash, 0xfbe27a);
        assert_eq!(theme.dark.paper, 0x1c1c1e);
        assert_eq!(theme.read.as_ref(), "New York");
    }

    #[test]
    fn themes_are_files_you_can_copy_and_the_choice_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        let mut look = Look::load(dir.path());
        assert_eq!(look.theme().id, "margin");
        assert_eq!(look.mode, Mode::Auto);
        assert!(dir.path().join("themes/margin.theme").is_file());
        assert!(dir.path().join("themes/mono.theme").is_file());
        std::fs::write(
            dir.path().join("themes/sepia.theme"),
            "name: Sepia\n[light]\npaper: #F4ECD8\n",
        )
        .unwrap();
        look.current = 3;
        look.mode = Mode::Dark;
        look.save(dir.path()).unwrap();
        let look = Look::load(dir.path());
        assert_eq!(look.theme().id, "mono");
        assert!(look.dark());
        assert_eq!(look.colors().paper, 0x101010);
        assert_eq!(look.themes.len(), 5);
        assert_eq!(look.themes[4].light.paper, 0xf4ecd8);
        // An older preference file from the prototype falls back to the default.
        std::fs::write(dir.path().join("appearance.json"), b"\"serif\"").unwrap();
        assert_eq!(Look::load(dir.path()).theme().id, "margin");
    }

    #[test]
    fn switching_light_and_dark_returns_to_following_the_system() {
        let dir = tempfile::tempdir().unwrap();
        let mut look = Look::load(dir.path());
        for system_dark in [false, true] {
            look.system_dark = system_dark;
            look.mode = Mode::Auto;
            look.switch_mode();
            assert_eq!(look.dark(), !system_dark);
            look.switch_mode();
            assert_eq!(look.mode, Mode::Auto);
        }
        // Chosen dark on a light Mac, which has since gone dark by itself.
        look.mode = Mode::Dark;
        look.switch_mode();
        assert_eq!(look.mode, Mode::Light);
        look.switch_mode();
        assert_eq!(look.mode, Mode::Auto);
    }

    #[test]
    fn the_reading_page_receives_the_theme_as_css_variables() {
        let dir = tempfile::tempdir().unwrap();
        let mut look = Look::load(dir.path());
        let page = look.page();
        assert_eq!(page["vars"]["--paper"], "#ffffff");
        assert_eq!(page["vars"]["--note-style"], "normal");
        assert_eq!(page["vars"]["--note-size"], "12.5px");
        assert_eq!(page["dark"], false);
        look.current = 3;
        let page = look.page();
        assert_eq!(page["vars"]["--wash"], "#ffef9f");
        assert_eq!(page["vars"]["--r-pop"], "0px");
        assert!(
            page["vars"]["--ui"]
                .as_str()
                .unwrap()
                .contains("IBM Plex Mono")
        );
        assert_eq!(page["themes"][3]["name"], "Mono");
        assert_eq!(page["themes"][3]["paper"], "#ffffff");
        assert!(page["css"].as_str().unwrap().contains("::before"));
        look.current = 0;
        assert!(!look.page()["css"].as_str().unwrap().contains("small-caps"));
        look.current = 1;
        assert!(look.page()["css"].as_str().unwrap().contains("#text"));
    }

    #[test]
    fn warm_ships_with_page_css_and_readable_highlights() {
        let warm = Theme::parse("warm", WARM);
        assert_eq!(warm.name.as_ref(), "Warm");
        assert_eq!(warm.light.paper, 0xf3f0e8);
        assert!(warm.css.starts_with("/*") && warm.css.contains("line-height"));
        // The [css] section is CSS, not tokens: nothing in it leaks into the colours.
        assert_eq!(warm.dark.wash, 0x5c4b1c);
        for (text, wash) in [
            (warm.light.print, warm.light.wash),
            (warm.dark.print, warm.dark.wash),
        ] {
            assert!(contrast(text, wash) >= 4.5, "{text:06x} on {wash:06x}");
        }
    }

    fn contrast(a: u32, b: u32) -> f32 {
        let lum = |c: u32| {
            let ch = |v: u32| {
                let v = v as f32 / 255.;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * ch(c >> 16 & 255) + 0.7152 * ch(c >> 8 & 255) + 0.0722 * ch(c & 255)
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn installing_a_theme_copies_it_in_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let look = Look::load(dir.path());
        let file = elsewhere.path().join("Night Owl.theme");
        std::fs::write(
            &file,
            "name: Night Owl\n[light]\npaper: #102030\n[css]\n#text { letter-spacing: .01em }\n",
        )
        .unwrap();
        let id = Look::install(dir.path(), &file).unwrap();
        assert_eq!(id, "night-owl");
        let look = look.reload_choosing(dir.path(), &id);
        assert_eq!(look.theme().name.as_ref(), "Night Owl");
        assert_eq!(look.colors().paper, 0x102030);
        assert!(
            look.page()["css"]
                .as_str()
                .unwrap()
                .contains("letter-spacing")
        );
        // The same file again is the same theme, not a copy.
        assert_eq!(Look::install(dir.path(), &file).unwrap(), "night-owl");
        // A file named like a built-in theme is kept beside it, not over it.
        let clash = elsewhere.path().join("margin.theme");
        std::fs::write(&clash, "name: Not Margin\n").unwrap();
        assert_eq!(Look::install(dir.path(), &clash).unwrap(), "margin-2");
        assert_eq!(Look::load(dir.path()).themes[0].name.as_ref(), "Margin");
        // A new version of an installed theme, saved by a browser as .txt, updates it.
        let update = elsewhere.path().join("night-owl.theme.txt");
        std::fs::write(&update, "name: Night Owl\n[light]\npaper: #203040\n").unwrap();
        assert_eq!(Look::install(dir.path(), &update).unwrap(), "night-owl");
        let look = Look::load(dir.path());
        assert_eq!(
            look.themes
                .iter()
                .filter(|t| t.name.as_ref() == "Night Owl")
                .count(),
            1
        );
        // A different theme that happens to share the file name is kept beside it.
        std::fs::write(&update, "name: Owl Two\n").unwrap();
        assert_eq!(Look::install(dir.path(), &update).unwrap(), "night-owl-2");
    }

    #[test]
    fn a_theme_written_on_another_system_still_reads() {
        let theme = Theme::parse(
            "mine",
            "\u{feff}name: Mine\r\n[ Light ]\r\npaper: #102030\r\n[ CSS ]\r\n#text { color: red }\r\n",
        );
        assert_eq!(theme.name.as_ref(), "Mine");
        assert_eq!(theme.light.paper, 0x102030);
        assert!(theme.css.contains("color: red"));
    }
}
