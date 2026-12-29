//! Bringing Zotero across: one sheet that counts first and asks once, then a receipt in the
//! book margin. The work is done by the same engine as `leafdesk zotero-import`.
use super::{Library, Shelf, capture, parts};
use crate::ui::{Skin, count, tilde, today};
use crate::zotero::{self, Counts, Options, Report, Source};
use gpui::{Context, Div, PathPromptOptions, div, prelude::*, px, rgb};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(super) struct Sheet {
    from: PathBuf,
    state: State,
}
enum State {
    Counting,
    Ready {
        source: Option<Source>,
        counts: Counts,
        bytes: u64,
    },
    Failed(String),
}
pub(super) struct Receipt {
    report: Report,
    took: Duration,
    file: Option<PathBuf>,
}

fn flag() -> PathBuf {
    crate::data_dir().join("zotero-offered")
}
fn size(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 1. {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", (bytes as f64 / 1e6).max(1.))
    }
}

impl Library {
    /// The first time Leafdesk runs beside a Zotero folder, it offers this once.
    pub(super) fn offer_zotero_once(&mut self, cx: &mut Context<Self>) {
        let Some(home) = dirs::home_dir() else { return };
        let zotero = home.join("Zotero");
        // Not when this library was already filled from Zotero, say from the command line.
        let imported = crate::library::capture::vault_root()
            .is_ok_and(|root| root.join("zotero-import.json").is_file());
        if flag().exists() || imported || !zotero.join("zotero.sqlite").is_file() {
            return;
        }
        let _ = std::fs::create_dir_all(crate::data_dir());
        let _ = std::fs::write(flag(), "");
        self.count_zotero(zotero, cx);
    }
    /// File ▸ Bring Zotero Across…
    pub fn bring_zotero(&mut self, cx: &mut Context<Self>) {
        let _ = std::fs::write(flag(), "");
        if let Some(zotero) = dirs::home_dir().map(|h| h.join("Zotero"))
            && zotero.join("zotero.sqlite").is_file()
        {
            return self.count_zotero(zotero, cx);
        }
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: true,
            multiple: false,
            prompt: Some("Choose the Zotero folder or an export".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(mut paths))) = chosen.await
                && let Some(path) = paths.pop()
            {
                let _ = this.update(cx, |this, cx| this.count_zotero(path, cx));
            }
        })
        .detach();
    }
    /// File ▸ Bring Apple Books Highlights Across. No questions: Apple Books is only read, and
    /// a second run adds only what is new, so it simply runs and says what it did.
    pub fn bring_apple_books(&mut self, cx: &mut Context<Self>) {
        let Some(from) = crate::apple_books::default_dir() else {
            return;
        };
        if !from.parent().is_some_and(Path::exists) {
            return self.say("Apple Books has not been used on this Mac.", cx);
        }
        self.working(
            "Bringing Apple Books highlights across. You can read while it works.",
            cx,
        );
        let work = cx.background_executor().spawn(async move {
            let root = capture::vault_root()?;
            let source = crate::apple_books::read(&from)?;
            let report = crate::apple_books::import(&source, &root)?;
            anyhow::Ok((root, report))
        });
        cx.spawn(async move |this, cx| {
            let done = work.await;
            let _ = this.update(cx, |this, cx| match done {
                Ok((root, report)) => {
                    this.queue(
                        crate::library::capture::folder(&root, crate::library::capture::SOURCES),
                        true,
                    );
                    this.advance(cx);
                    this.read(cx);
                    this.say(crate::apple_books::summary(&report), cx);
                }
                Err(e) => this.say(
                    format!("Apple Books highlights did not come across. {e:#}"),
                    cx,
                ),
            });
        })
        .detach();
    }
    fn count_zotero(&mut self, from: PathBuf, cx: &mut Context<Self>) {
        self.find = None;
        self.sheet = Some(Sheet {
            from: from.clone(),
            state: State::Counting,
        });
        let work = cx.background_executor().spawn(async move {
            let source = zotero::read(&from, &Options::default())?;
            let (counts, bytes) = (source.counts(), source.file_bytes());
            anyhow::Ok((source, counts, bytes))
        });
        cx.spawn(async move |this, cx| {
            let counted = work.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(sheet) = this.sheet.as_mut() {
                    sheet.state = match counted {
                        Ok((source, counts, bytes)) => State::Ready {
                            source: Some(source),
                            counts,
                            bytes,
                        },
                        Err(e) => State::Failed(format!("{e:#}")),
                    };
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
    fn import_zotero(&mut self, cx: &mut Context<Self>) {
        let Some(Sheet {
            from,
            state: State::Ready { source, counts, .. },
        }) = self.sheet.as_mut()
        else {
            return;
        };
        let Some(source) = source.take() else { return };
        let (from, items) = (from.clone(), counts.items);
        // Files already in a folder the reader added are linked there, not copied twice.
        let inbox = super::inbox()
            .map(|root| crate::library::capture::folder(&root, crate::library::capture::SOURCES));
        let options = Options {
            also_in: self
                .tally
                .folders
                .iter()
                .map(|(path, _)| path.clone())
                .filter(|path| Some(path) != inbox.as_ref())
                .collect(),
            ..Default::default()
        };
        self.sheet = None;
        self.working(
            format!(
                "Bringing {} items across from Zotero. You can read while it works.",
                count(items)
            ),
            cx,
        );
        let started = Instant::now();
        let work = cx.background_executor().spawn(async move {
            let root = capture::vault_root()?;
            let report = zotero::import(&source, &root, &options)?;
            let file = root.join(format!("zotero-import-{}.md", today()));
            let saved = std::fs::write(&file, zotero::receipt_text(&from, &root, &report)).is_ok();
            anyhow::Ok((root, report, saved.then_some(file)))
        });
        cx.spawn(async move |this, cx| {
            let done = work.await;
            let _ = this.update(cx, |this, cx| match done {
                Ok((root, report, file)) => {
                    this.receipt = Some(Receipt {
                        report,
                        took: started.elapsed(),
                        file,
                    });
                    this.chosen = None;
                    this.shelf = Shelf::All;
                    this.status = None;
                    this.queue(
                        crate::library::capture::folder(&root, crate::library::capture::SOURCES),
                        true,
                    );
                    this.advance(cx);
                    this.read(cx);
                    cx.notify();
                }
                Err(e) => this.say(format!("Zotero did not come across. {e:#}"), cx),
            });
        })
        .detach();
    }
}

pub(super) fn draw(sheet: &Sheet, skin: &Skin, cx: &mut Context<Library>) -> Div {
    let said = |text: String| {
        div()
            .mb(px(14.))
            .text_size(skin.label(14.5))
            .line_height(px(22.))
            .text_color(rgb(skin.c.quiet))
            .child(text)
    };
    let mut bx = div()
        .w(px(560.))
        .max_w(gpui::relative(0.92))
        .flex()
        .flex_col()
        .bg(rgb(skin.c.paper))
        .rounded(skin.r_pop)
        .border_1()
        .border_color(skin.float_edge())
        .shadow(skin.lift())
        .px(px(32.))
        .py(px(28.))
        .child(
            div()
                .mb(px(6.))
                .font_family(skin.read.clone())
                .font_weight(skin.heading_weight)
                .text_size(px(23.))
                .line_height(px(30.))
                .child("Bring your Zotero library across"),
        )
        .child(said(format!(
            "Found at {}. Zotero is not changed, and you can keep using it.",
            tilde(&sheet.from)
        )));
    let mut ready = false;
    match &sheet.state {
        State::Counting => bx = bx.child(said("Counting what is there…".into())),
        State::Failed(why) => bx = bx.child(said(format!("It could not be read. {why}"))),
        State::Ready { counts, bytes, .. } => {
            ready = true;
            let mut tally = div()
                .mt(px(2.))
                .mb(px(18.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .text_size(skin.label(15.));
            for (n, what) in [
                (counts.items, "items".to_owned()),
                (counts.files, format!("attached files, {}", size(*bytes))),
                (counts.collections, "collections".to_owned()),
                (
                    counts.annotations + counts.notes,
                    "highlights and notes".to_owned(),
                ),
            ] {
                tally = tally.child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(16.))
                        .child(
                            div()
                                .w(px(64.))
                                .flex()
                                .justify_end()
                                .font_family(skin.read.clone())
                                .font_weight(skin.title_weight)
                                .text_size(px(17.))
                                .child(count(n)),
                        )
                        .child(div().text_color(rgb(skin.c.quiet)).child(what)),
                );
            }
            let root = super::inbox().map(|p| tilde(&p)).unwrap_or_default();
            let mut copy = format!(
                "The files are copied to {root}. Needs {}. A file already in one of your folders is not copied twice.",
                size(*bytes)
            );
            if counts.missing_files > 0 {
                copy.push_str(&if counts.missing_files == 1 {
                    " One file is listed in Zotero but is not on this computer; its record still comes across.".to_owned()
                } else {
                    format!(
                        " {} files are listed in Zotero but are not on this computer; their records still come across.",
                        count(counts.missing_files)
                    )
                });
            }
            bx = bx.child(tally).child(said(copy));
        }
    }
    bx.child(
        div()
            .mt(px(6.))
            .flex()
            .justify_end()
            .gap(px(10.))
            .child(
                parts::button(
                    "not-now",
                    if ready { "Not now" } else { "Close" },
                    parts::Kind::Ghost,
                    skin,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.sheet = None;
                    cx.notify()
                })),
            )
            .when(ready, |d| {
                d.child(
                    parts::button("bring", "Bring them across", parts::Kind::Ink, skin)
                        .on_click(cx.listener(|this, _, _, cx| this.import_zotero(cx))),
                )
            }),
    )
}

/// The receipt: every number is "of" Zotero's own count.
pub(super) fn receipt(receipt: &Receipt, skin: &Skin, cx: &mut Context<Library>) -> Div {
    let (s, i) = (&receipt.report.source, &receipt.report.imported);
    let small = |text: String| {
        div()
            .text_size(skin.label(13.))
            .line_height(px(19.))
            .text_color(rgb(skin.c.quiet))
            .child(text)
    };
    let secs = receipt.took.as_secs().max(1);
    let mut out = div().flex().flex_col().gap(px(14.)).child(
        div()
            .child(
                div()
                    .font_family(skin.read.clone())
                    .font_weight(skin.title_weight)
                    .text_size(px(19.))
                    .line_height(px(24.))
                    .child(if receipt.report.complete() {
                        "Zotero is across"
                    } else {
                        "Zotero came across in part"
                    }),
            )
            .child(small(format!(
                "Finished in {secs} {}",
                if secs == 1 { "second" } else { "seconds" }
            ))),
    );
    let mut rows = div()
        .flex()
        .flex_col()
        .gap(px(5.))
        .text_size(skin.label(14.));
    for (got, of, what) in [
        (i.items, s.items, "items"),
        (i.files, s.files, "files"),
        (i.collections, s.collections, "collections"),
        (
            i.annotations + i.notes,
            s.annotations + s.notes,
            "highlights and notes, now Markdown",
        ),
    ] {
        rows = rows.child(
            div()
                .flex()
                .items_baseline()
                .gap(px(10.))
                .child(
                    div()
                        .w(px(52.))
                        .flex_none()
                        .flex()
                        .justify_end()
                        .font_family(skin.read.clone())
                        .font_weight(skin.title_weight)
                        .text_size(px(16.))
                        .child(count(got)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(rgb(skin.c.quiet))
                        .child(format!("of {} {what}", count(of))),
                ),
        );
    }
    out = out.child(rows);
    let r = &receipt.report;
    let mut said = div().flex().flex_col().gap(px(8.));
    if r.linked > 0 {
        said = said.child(small(format!(
            "{} already on disk, left where you had {}.",
            count(r.linked),
            if r.linked == 1 { "it" } else { "them" }
        )));
    }
    if s.missing_files > 0 {
        said = said.child(small(if s.missing_files == 1 {
            "One file is not on this computer. Zotero had only the reference; its record names it."
                .to_owned()
        } else {
            format!(
                "{} files are not on this computer. Zotero had only the reference; each record names them.",
                count(s.missing_files)
            )
        }));
    }
    if s.snapshots > 0 {
        said = said.child(small(if s.snapshots == 1 {
            "One saved web page was skipped.".to_owned()
        } else {
            format!("{} saved web pages were skipped.", count(s.snapshots))
        }));
    }
    if r.warnings.is_empty() {
        said = said.child(small("Nothing failed.".into()));
    } else {
        for warning in r.warnings.iter().take(6) {
            said = said.child(small(warning.clone()));
        }
        if r.warnings.len() > 6 {
            said = said.child(small(format!(
                "{} more are listed in the receipt file.",
                r.warnings.len() - 6
            )));
        }
    }
    out = out.child(said);
    if let Some(file) = receipt.file.clone() {
        let print = skin.c.print;
        out = out.child(
            div()
                .id("receipt-file")
                .text_size(skin.label(13.))
                .line_height(px(19.))
                .text_color(rgb(skin.c.quiet))
                .cursor_pointer()
                .hover(move |s| s.text_color(rgb(print)))
                .child(format!("This receipt is kept at {}", tilde(&file)))
                .on_click(cx.listener(move |_, _, _, cx| cx.reveal_path(&file))),
        );
    }
    out
}
