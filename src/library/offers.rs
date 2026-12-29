//! New books in Downloads, offered and never added by themselves. A quiet count on the home
//! screen opens a list: tick what to add, or add them all; what is added waits in Unfiled, and
//! then the Downloads copies can go to the Trash.
use super::{Library, capture, covers, details, parts};
use crate::ui::{Skin, TRASH, count};
use gpui::{Context, Div, FontWeight, div, prelude::*, px, rgb};
use leafdesk_core::library::downloads::{self, Offer};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// How often Downloads is looked at again while LeafDesk is open.
const EVERY: Duration = Duration::from_secs(60);

pub(super) struct Offers {
    /// Books left unticked: these are not added, and not offered again.
    unticked: HashSet<PathBuf>,
    state: Step,
}
enum Step {
    Choosing,
    Adding,
    /// Added; the Downloads copies could now go to the Trash.
    Added {
        titles: usize,
        files: Vec<PathBuf>,
    },
}

fn size(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb >= 10. {
        format!("{mb:.0} MB")
    } else {
        format!("{:.1} MB", mb.max(0.1))
    }
}
fn age(arrived: u64) -> String {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    match now.saturating_sub(arrived) / 86_400 {
        0 => "today".into(),
        1 => "yesterday".into(),
        d if d < 14 => format!("{d} days ago"),
        d => format!("{} weeks ago", d / 7),
    }
}
fn about(offer: &Offer) -> String {
    let mut parts = Vec::new();
    if !offer.author.is_empty() {
        parts.push(offer.author.clone());
    }
    parts.push(offer.format.to_ascii_uppercase());
    if offer.format == "pdf" {
        parts.push(format!("{} pages", count(offer.pages)));
    }
    parts.push(size(offer.size));
    parts.push(age(offer.arrived));
    parts.join(" · ")
}

impl Library {
    /// Look at Downloads now and then, in the background, for books to offer.
    pub(super) fn watch_downloads(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                if this
                    .update(cx, |this, cx| this.look_in_downloads(cx))
                    .is_err()
                {
                    break;
                }
                cx.background_executor().timer(EVERY).await;
            }
        })
        .detach();
    }
    pub(super) fn look_in_downloads(&mut self, cx: &mut Context<Self>) {
        let Some(from) = downloads::folder() else {
            return;
        };
        let work = cx.background_executor().spawn(async move {
            let root = capture::vault_root()?;
            downloads::scan(&root, &crate::data_dir(), &from, SystemTime::now())
        });
        cx.spawn(async move |this, cx| {
            let found = work.await;
            let _ = this.update(cx, |this, cx| {
                if let Ok(found) = found
                    && found != this.downloads
                {
                    this.downloads = found;
                    cx.notify();
                }
            });
        })
        .detach();
    }
    pub(super) fn open_offers(&mut self, cx: &mut Context<Self>) {
        self.offers = Some(Offers {
            unticked: HashSet::new(),
            state: Step::Choosing,
        });
        cx.notify();
    }
    pub(super) fn close_offers(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.offers.as_ref().map(|o| &o.state), Some(Step::Adding)) {
            self.offers = None;
            cx.notify();
        }
    }
    fn tick(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if let Some(offers) = &mut self.offers
            && !offers.unticked.remove(&path)
        {
            offers.unticked.insert(path);
        }
        cx.notify();
    }
    /// Add the ticked books, or all of them; the unticked are not offered again.
    fn add_offers(&mut self, all: bool, cx: &mut Context<Self>) {
        let Some(offers) = &mut self.offers else {
            return;
        };
        let (add, decline): (Vec<_>, Vec<_>) = self
            .downloads
            .iter()
            .map(|o| o.path.clone())
            .partition(|p| all || !offers.unticked.contains(p));
        offers.state = Step::Adding;
        let total = add.len();
        self.working(
            if total == 1 {
                "Adding 1 book from Downloads…".to_owned()
            } else {
                format!("Adding {total} books from Downloads…")
            },
            cx,
        );
        let job = cx.background_executor().spawn(async move {
            let root = capture::vault_root()?;
            let data = crate::data_dir();
            for path in &decline {
                let _ = downloads::decline(&data, path);
            }
            let mut added = Vec::new();
            let mut records = Vec::new();
            let mut failed = Vec::new();
            for path in add {
                match capture::capture_file(&root, &path) {
                    Ok(saved) => {
                        records.push(saved);
                        added.push(path);
                    }
                    Err(e) => failed.push(format!("{}: {e:#}", path.display())),
                }
            }
            anyhow::Ok((root, added, records, failed))
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok((root, added, records, failed)) => {
                        let n = added.len();
                        if n == 0 && failed.is_empty() {
                            this.say("Those won’t be offered again.", cx);
                        } else if failed.is_empty() {
                            this.settle(
                                vec![(
                                    if n == 1 {
                                        "Added 1 book to Unfiled.".to_owned()
                                    } else {
                                        format!("Added {n} books to Unfiled.")
                                    },
                                    false,
                                )],
                                cx,
                            );
                        } else {
                            this.say(
                                format!(
                                    "Added {n}; {} couldn’t be added. {}",
                                    failed.len(),
                                    failed.join("; ")
                                ),
                                cx,
                            );
                        }
                        this.offers = (n > 0).then(|| Offers {
                            unticked: HashSet::new(),
                            state: Step::Added {
                                titles: n,
                                files: added,
                            },
                        });
                        this.look_up(records, cx);
                        this.queue(capture::folder(&root, capture::SOURCES), true);
                        this.advance(cx);
                        this.read(cx);
                    }
                    Err(e) => {
                        this.offers = None;
                        this.say(format!("Couldn’t add from Downloads. {e:#}"), cx);
                    }
                }
                this.look_in_downloads(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    /// Titles, authors and covers for what was just added, without holding up the adding.
    fn look_up(&mut self, records: Vec<capture::Capture>, cx: &mut Context<Self>) {
        let work = cx.background_executor().spawn(async move {
            for saved in &records {
                let _ = details::fill(&saved.record);
                let _ = covers::cache_capture(saved);
            }
        });
        cx.spawn(async move |this, cx| {
            work.await;
            let _ = this.update(cx, |this, cx| {
                this.read_sources_again(cx);
                this.read(cx);
            });
        })
        .detach();
    }
    /// The Downloads copies of what was just added go to the Trash, where they can be put back.
    fn trash_added(&mut self, cx: &mut Context<Self>) {
        let Some(Offers {
            state: Step::Added { files, .. },
            ..
        }) = self.offers.take()
        else {
            return;
        };
        let job = cx.background_executor().spawn(async move {
            let mut moved = 0;
            let mut failed = Vec::new();
            for path in files {
                match downloads::trash(&path) {
                    Ok(()) => moved += 1,
                    Err(e) => failed.push(format!("{e:#}")),
                }
            }
            (moved, failed)
        });
        cx.spawn(async move |this, cx| {
            let (moved, failed) = job.await;
            let _ = this.update(cx, |this, cx| {
                let what = if moved == 1 {
                    format!("Moved 1 file from Downloads to the {TRASH}.")
                } else {
                    format!("Moved {moved} files from Downloads to the {TRASH}.")
                };
                if failed.is_empty() {
                    this.say(what, cx);
                } else {
                    this.say(format!("{what} {}", failed.join("; ")), cx);
                }
                this.look_in_downloads(cx);
            });
        })
        .detach();
        cx.notify();
    }

    /// The home screen's quiet line: how many books wait in Downloads.
    pub(super) fn downloads_link(&self, skin: &Skin, cx: &mut Context<Self>) -> Option<Div> {
        if self.downloads.is_empty() {
            return None;
        }
        let n = self.downloads.len();
        let print = skin.c.print;
        Some(
            div().flex_none().mr(px(18.)).child(
                div()
                    .id("to-downloads")
                    .cursor_pointer()
                    .text_size(skin.label(13.))
                    .text_color(rgb(skin.c.faint))
                    .hover(move |s| s.text_color(rgb(print)))
                    .child(if n == 1 {
                        "1 new in Downloads".to_owned()
                    } else {
                        format!("{n} new in Downloads")
                    })
                    .on_click(cx.listener(|this, _, _, cx| this.open_offers(cx))),
            ),
        )
    }

    pub(super) fn offers_sheet(&self, offers: &Offers, skin: &Skin, cx: &mut Context<Self>) -> Div {
        let said = |text: String| {
            div()
                .text_size(skin.label(14.5))
                .line_height(px(22.))
                .text_color(rgb(skin.c.quiet))
                .child(text)
        };
        let title = |text: &'static str| {
            div()
                .font_family(skin.read.clone())
                .font_weight(skin.heading_weight)
                .text_size(px(23.))
                .line_height(px(30.))
                .child(text)
        };
        let bx = div()
            .w(px(600.))
            .max_w(gpui::relative(0.92))
            .flex()
            .flex_col()
            .gap(px(14.))
            .bg(rgb(skin.c.paper))
            .rounded(skin.r_pop)
            .border_1()
            .border_color(skin.float_edge())
            .shadow(skin.lift())
            .px(px(32.))
            .py(px(28.))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation());
        match &offers.state {
            Step::Added { titles, files } => {
                let n = files.len();
                bx.child(title("Added to Unfiled"))
                    .child(said(format!(
                        "{} now waiting in Unfiled. The {} in Downloads can go to the {TRASH}, from where you can still put {} back.",
                        if *titles == 1 { "1 book is".to_owned() } else { format!("{titles} books are") },
                        if n == 1 { "copy".to_owned() } else { format!("{n} copies") },
                        if n == 1 { "it" } else { "them" },
                    )))
                    .child(
                        div()
                            .mt(px(6.))
                            .flex()
                            .gap(px(10.))
                            .justify_end()
                            .child(
                                parts::button("offers-keep", "Keep them", parts::Kind::Ghost, skin)
                                    .on_click(cx.listener(|this, _, _, cx| this.close_offers(cx))),
                            )
                            .child(
                                parts::button(
                                    "offers-trash",
                                    if n == 1 {
                                        format!("Move 1 file to {TRASH}")
                                    } else {
                                        format!("Move {n} files to {TRASH}")
                                    },
                                    parts::Kind::Solid,
                                    skin,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.trash_added(cx))),
                            ),
                    )
            }
            Step::Choosing | Step::Adding => {
                let adding = matches!(offers.state, Step::Adding);
                let ticked = self
                    .downloads
                    .iter()
                    .filter(|o| !offers.unticked.contains(&o.path))
                    .count();
                let mut list = div()
                    .id("offers-list")
                    .max_h(px(380.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .border_t_1()
                    .border_color(rgb(skin.c.rule));
                for (i, offer) in self.downloads.iter().enumerate() {
                    let on = !offers.unticked.contains(&offer.path);
                    let path = offer.path.clone();
                    list = list.child(
                        div()
                            .id(("offer", i))
                            .flex()
                            .items_start()
                            .gap(px(12.))
                            .py(px(10.))
                            .border_b_1()
                            .border_color(rgb(skin.c.rule))
                            .cursor_pointer()
                            .child(
                                div()
                                    .mt(px(2.))
                                    .size(px(16.))
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(4.))
                                    .border_1()
                                    .border_color(rgb(if on { skin.c.print } else { skin.c.rule }))
                                    .when(on, |d| {
                                        d.bg(rgb(skin.c.print))
                                            .text_color(rgb(skin.c.paper))
                                            .text_size(px(11.))
                                            .font_weight(FontWeight::BOLD)
                                            .child("✓")
                                    }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .line_clamp(2)
                                            .font_family(skin.read.clone())
                                            .font_weight(skin.title_weight)
                                            .text_size(px(15.))
                                            .line_height(px(19.))
                                            .text_color(rgb(if on {
                                                skin.c.print
                                            } else {
                                                skin.c.faint
                                            }))
                                            .child(offer.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(skin.label(12.))
                                            .text_color(rgb(skin.c.faint))
                                            .child(about(offer)),
                                    ),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !adding {
                                    this.tick(path.clone(), cx)
                                }
                            })),
                    );
                }
                let all = self.downloads.len();
                bx.child(title("New in Downloads"))
                    .child(said(
                        "Nothing is added until you say. Ticked books go to Unfiled; unticked ones are not offered again.".into(),
                    ))
                    .child(list)
                    .child(
                        div()
                            .mt(px(6.))
                            .flex()
                            .gap(px(10.))
                            .items_center()
                            .child(
                                div()
                                    .id("offers-later")
                                    .flex_1()
                                    .cursor_pointer()
                                    .text_size(skin.label(13.))
                                    .text_color(rgb(skin.c.quiet))
                                    .child(if adding { "Adding…" } else { "Later" })
                                    .on_click(cx.listener(|this, _, _, cx| this.close_offers(cx))),
                            )
                            .when(!adding && ticked < all, |d| {
                                d.child(
                                    parts::button(
                                        "offers-all",
                                        format!("Add all {all}"),
                                        parts::Kind::Ghost,
                                        skin,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| this.add_offers(true, cx))),
                                )
                            })
                            .when(!adding && ticked == 0, |d| {
                                d.child(
                                    parts::button(
                                        "offers-none",
                                        "Don’t offer these again",
                                        parts::Kind::Solid,
                                        skin,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| this.add_offers(false, cx))),
                                )
                            })
                            .when(!adding && ticked > 0, |d| {
                                d.child(
                                    parts::button(
                                        "offers-add",
                                        if ticked == all {
                                            format!("Add all {all}")
                                        } else {
                                            format!("Add {ticked} ticked")
                                        },
                                        parts::Kind::Solid,
                                        skin,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| this.add_offers(false, cx))),
                                )
                            }),
                    )
            }
        }
    }
}
