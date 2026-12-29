//! The design system as GPUI values: the current theme's tokens and the few shapes every
//! screen shares. Sizes and layout come from docs/design/README.md and never from a theme.
use crate::theme::{Colors, Look, available};
use gpui::{
    App, BoxShadow, ClickEvent, Div, ElementId, FontWeight, Hsla, InteractiveElement, Pixels, Rgba,
    SharedString, Stateful, StatefulInteractiveElement, Styled, WindowControlArea, div, hsla,
    point, px, rgb, rgba,
};
use std::path::Path;

/// Empty title-bar space: drags the window, and a double-click does what the system setting
/// says (zoom by default). macOS leaves the double-click to the app when the title bar is
/// transparent, so without this it does nothing. Controls in the bar stop propagation.
pub fn title_bar_space(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .window_control_area(WindowControlArea::Drag)
        .on_click(|event: &ClickEvent, window, _| {
            if event.click_count() == 2 {
                window.titlebar_double_click();
            }
        })
}

/// Room at the left of the top bar. On the Mac the window's own buttons sit there, over the
/// app's bar; elsewhere the system draws a title bar above it.
pub const BAR_LEFT: f32 = if cfg!(target_os = "macos") { 84. } else { 20. };
/// How a shortcut or a place is called here: the Mac's way, or everyone else's.
pub const fn here(mac: &'static str, other: &'static str) -> &'static str {
    if cfg!(target_os = "macos") {
        mac
    } else {
        other
    }
}
pub const TRASH: &str = if cfg!(windows) {
    "Recycle Bin"
} else {
    "Trash"
};

#[derive(Clone)]
pub struct Skin {
    pub c: Colors,
    pub read: SharedString,
    pub ui: SharedString,
    pub note_italic: bool,
    pub note_ui: bool,
    pub r_control: Pixels,
    pub r_pop: Pixels,
    pub r_cover: Pixels,
    pub shadow: bool,
    pub scale: f32,
    pub title_weight: FontWeight,
    pub heading_weight: FontWeight,
    pub dark: bool,
}

impl Skin {
    pub fn of(cx: &App) -> Self {
        let look = cx.global::<Look>();
        let theme = look.theme();
        Self {
            c: look.colors(),
            read: available(&theme.read),
            ui: available(&theme.ui),
            note_italic: theme.note_italic,
            note_ui: theme.note_ui,
            r_control: px(theme.r_control),
            r_pop: px(theme.r_pop),
            r_cover: px(theme.r_cover),
            shadow: theme.shadow,
            scale: theme.ui_scale,
            title_weight: FontWeight(theme.title_weight),
            heading_weight: FontWeight(theme.heading_weight),
            dark: look.dark(),
        }
    }

    /// A label size in the interface face, scaled by the theme (Mono's labels run smaller).
    pub fn label(&self, size: f32) -> Pixels {
        px(size * self.scale)
    }

    /// The one lift under things that float: find bar, sheet. Mono draws an outline instead.
    pub fn lift(&self) -> Vec<BoxShadow> {
        if !self.shadow {
            return Vec::new();
        }
        let (near, far) = if self.dark { (0.5, 0.6) } else { (0.08, 0.14) };
        vec![
            BoxShadow {
                color: hsla(0., 0., 0.08, near),
                offset: point(px(0.), px(1.)),
                blur_radius: px(2.),
                spread_radius: px(0.),
            },
            BoxShadow {
                color: hsla(0., 0., 0.08, far),
                offset: point(px(0.), px(10.)),
                blur_radius: px(32.),
                spread_radius: px(0.),
            },
        ]
    }

    /// The colour of the outline around a floating thing.
    pub fn float_edge(&self) -> Rgba {
        rgb(if self.shadow {
            self.c.rule
        } else {
            self.c.print
        })
    }

    pub fn cover_shadow(&self) -> Vec<BoxShadow> {
        if !self.shadow {
            return vec![BoxShadow {
                color: hsla(0., 0., 0., 0.12),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
            }];
        }
        vec![BoxShadow {
            color: hsla(0., 0., 0.08, if self.dark { 0.6 } else { 0.28 }),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
        }]
    }

    /// The dimming behind the find bar and the sheet.
    pub fn scrim(&self) -> Rgba {
        if self.dark {
            rgba(0x00000066)
        } else {
            rgba(0x16171a24)
        }
    }

    /// The reader's own words: a note, in the theme's hand.
    pub fn hand(&self, size: f32) -> Div {
        let base = div()
            .text_color(rgb(self.c.print))
            .line_height(gpui::relative(1.45));
        let base = if self.note_ui {
            base.font_family(self.ui.clone())
                .text_size(px((size - 2.5) * self.scale))
        } else {
            base.font_family(self.read.clone()).text_size(px(size - 2.))
        };
        if self.note_italic {
            base.italic()
        } else {
            base
        }
    }
}

pub fn hsl(color: u32) -> Hsla {
    rgb(color).into()
}

/// A path as the reader would write it: `~/Documents/papers`.
pub fn tilde(path: &Path) -> String {
    if let Some(home) = dirs::home_dir()
        && let Ok(rest) = path.strip_prefix(&home)
    {
        return if rest.as_os_str().is_empty() {
            "~".into()
        } else {
            format!("~/{}", rest.display())
        };
    }
    path.display().to_string()
}

/// Today's date as `2026-12-11` (UTC), for file names.
pub fn today() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86400)
        .unwrap_or(0) as i64;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (
        doy - (153 * mp + 2) / 5 + 1,
        if mp < 10 { mp + 3 } else { mp - 9 },
    );
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// 1284 → "1,284".
pub fn count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_are_grouped_and_home_paths_are_shortened() {
        assert_eq!(count(7), "7");
        assert_eq!(count(1284), "1,284");
        assert_eq!(count(1000000), "1,000,000");
        let home = dirs::home_dir().unwrap();
        assert_eq!(tilde(&home.join("Documents/papers")), "~/Documents/papers");
        assert_eq!(tilde(Path::new("/Volumes/books")), "/Volumes/books");
    }
}
