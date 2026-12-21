//! Finding words in the book being read. The bar is part of the page (page.js); this side
//! holds the folded text, the matches and which one is current, and turns chapters.
use super::Reader;
use crate::book::find::{Finder, Hit, drawn_text, first_from};
use gpui::Context;
use serde_json::{Value, json};
use std::ops::Range;

#[derive(Default)]
pub(super) struct Find {
    open: bool,
    /// Kept while the book is open, so finding again is immediate.
    finder: Option<Finder>,
    reading: bool,
    failed: Option<String>,
    query: String,
    /// None until something has been looked for.
    hits: Option<Vec<Hit>>,
    now: usize,
    /// What was on screen when the words were looked for; the first match shown is the next.
    from: (usize, u32),
    /// The next page shown goes to the current match.
    go: bool,
    /// A PDF page's words as drawn, whose places differ from those in the file's text.
    drawn: Option<(usize, String)>,
}

impl Find {
    pub(super) fn close(&mut self) {
        self.open = false;
        self.go = false;
        self.hits = None;
    }
    fn look(&mut self) {
        self.now = 0;
        self.go = false;
        self.hits = self.finder.as_ref().and_then(|f| f.find(&self.query));
        if let Some(first) = self
            .hits
            .as_ref()
            .and_then(|hits| first_from(hits, self.from.0, self.from.1))
        {
            self.now = first;
            self.go = true;
        }
    }
    fn count(&self) -> String {
        match self.hits.as_ref().map(Vec::len) {
            None => String::new(),
            Some(0) => "No matches".into(),
            Some(total) => format!("{} of {total}", self.now + 1),
        }
    }
    /// Why words that are in the book may not be found, said plainly.
    fn note(&self) -> String {
        if let Some(error) = &self.failed {
            return error.clone();
        }
        let Some(finder) = &self.finder else {
            return "Reading the text…".into();
        };
        if finder.blank() == finder.len() {
            "There is no text to search here. The pages are pictures, as in a scan.".into()
        } else if finder.blank() * 2 > finder.len() {
            "Most of these pages are pictures without text, so not everything can be found.".into()
        } else {
            String::new()
        }
    }
    /// The matches in one chapter, for a book whose text runs on from chapter to chapter.
    pub(super) fn places(&self, chapter: usize) -> Option<Vec<[u32; 2]>> {
        let hits = self.hits.as_deref().filter(|_| self.open)?;
        let first = hits.partition_point(|h| h.chapter < chapter);
        let end = hits.partition_point(|h| h.chapter <= chapter);
        let place = |h: &Hit| [h.place.start, h.place.end];
        Some(hits[first..end].iter().map(place).collect())
    }
    /// What the page shows for `chapter`: its matches and the current one. A PDF page passes
    /// its markup when it has just been drawn.
    pub(super) fn shown(
        &mut self,
        chapter: usize,
        drawn: Option<&std::borrow::Cow<'_, str>>,
    ) -> Option<Value> {
        if let Some(html) = drawn {
            self.drawn = Some((chapter, drawn_text(html)));
        }
        if !self.open {
            return None;
        }
        let hits = self.hits.as_deref().unwrap_or_default();
        let first = hits.partition_point(|h| h.chapter < chapter);
        let end = hits.partition_point(|h| h.chapter <= chapter);
        let mut places: Vec<Range<u32>> =
            hits[first..end].iter().map(|h| h.place.clone()).collect();
        let mut now = (first..end).contains(&self.now).then(|| self.now - first);
        if let Some((page, text)) = &self.drawn
            && *page == chapter
            && !places.is_empty()
        {
            places = Finder::new([text])
                .find(&self.query)
                .unwrap_or_default()
                .into_iter()
                .map(|h| h.place)
                .collect();
            now = now
                .filter(|_| !places.is_empty())
                .map(|n| n.min(places.len() - 1));
        }
        let go = std::mem::take(&mut self.go) && now.is_some();
        let places: Vec<_> = places.iter().map(|p| [p.start, p.end]).collect();
        Some(
            json!({"said":self.count(),"note":self.note(),"total":hits.len(),"chapter":chapter,"places":places,"now":now,"go":go}),
        )
    }
}

impl Reader {
    /// A find command from the menus or the keyboard: the page's bar needs the keys.
    pub fn find_command(&self, command: &str) {
        if let Some(view) = self.surface.borrow().as_ref() {
            view.focus();
        }
        self.eval("command", json!(command));
    }
    pub(super) fn find_open(&mut self, cx: &mut Context<Self>) {
        self.find.open = true;
        self.find.query.clear();
        if self.find.finder.is_none() && !self.find.reading {
            self.find.reading = true;
            self.find.failed = None;
            let mut pages: Vec<String> =
                self.book.chapters.iter().map(|c| c.text.clone()).collect();
            // A PDF is opened a page at a time, so its text is read now.
            let paper = (self.is_paper() && pages.iter().all(|p| p.trim().is_empty()))
                .then(|| self.book.path.clone());
            let work = cx.background_executor().spawn(async move {
                if let Some(path) = paper {
                    pages = crate::book::pdf_text(&path)?;
                }
                anyhow::Ok(Finder::new(pages))
            });
            cx.spawn(async move |this, cx| {
                let result = work.await;
                let _ = this.update(cx, |reader, cx| {
                    reader.find.reading = false;
                    match result {
                        Ok(finder) => reader.find.finder = Some(finder),
                        Err(error) => {
                            reader.find.failed = Some(format!("Couldn’t read the text. {error:#}"))
                        }
                    }
                    if reader.find.open {
                        reader.find.look();
                        reader.show_found(cx);
                    }
                });
            })
            .detach();
        }
        self.show_found(cx);
    }
    pub(super) fn find_text(&mut self, query: String, from: (usize, u32), cx: &mut Context<Self>) {
        if self.find.open {
            self.find.from = from;
            self.find.query = query;
            self.find.look();
            self.show_found(cx);
        }
    }
    pub(super) fn find_step(&mut self, back: bool, cx: &mut Context<Self>) {
        let total = self.find.hits.as_ref().map_or(0, Vec::len);
        if !self.find.open || total == 0 {
            return;
        }
        self.find.now = (self.find.now + if back { total - 1 } else { 1 }) % total;
        self.find.go = true;
        self.show_found(cx);
    }
    /// Shows the matches in this chapter, or turns to the chapter the current one is in. The
    /// saved reading position is left alone: a look at a match is not reading.
    fn show_found(&mut self, cx: &mut Context<Self>) {
        let there = self
            .find
            .hits
            .as_ref()
            .and_then(|hits| hits.get(self.find.now))
            .map(|hit| hit.chapter);
        if self.find.go
            && let Some(chapter) = there
            && chapter != self.chapter
        {
            self.chapter = chapter;
            self.offset = 0.;
            let page = self.page(0., None, None);
            self.eval("page", page);
            cx.notify();
            return;
        }
        if let Some(found) = self.find.shown(self.chapter, None) {
            self.eval("found", found);
        }
    }
}
