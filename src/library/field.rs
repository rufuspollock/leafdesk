use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementInputHandler, EntityInputHandler,
    EventEmitter, FocusHandle, Focusable, KeyBinding, MouseButton, Pixels, Point, ShapedLine,
    TextRun, UTF16Selection, Window, actions, canvas, div, fill, point, prelude::*, px, rgb, size,
};
use std::ops::Range;

actions!(
    leafdesk_query,
    [
        Left,
        Right,
        ExtendLeft,
        ExtendRight,
        Home,
        End,
        SelectAll,
        DeleteLeft,
        DeleteRight,
        Cut,
        Copy,
        Paste,
        Clear,
        Submit
    ]
);

pub(super) fn bind(cx: &mut App) {
    let c = Some("LeafdeskQuery");
    cx.bind_keys([
        KeyBinding::new("left", Left, c),
        KeyBinding::new("right", Right, c),
        KeyBinding::new("shift-left", ExtendLeft, c),
        KeyBinding::new("shift-right", ExtendRight, c),
        KeyBinding::new("secondary-left", Home, c),
        KeyBinding::new("secondary-right", End, c),
        KeyBinding::new("secondary-a", SelectAll, c),
        KeyBinding::new("backspace", DeleteLeft, c),
        KeyBinding::new("delete", DeleteRight, c),
        KeyBinding::new("secondary-x", Cut, c),
        KeyBinding::new("secondary-c", Copy, c),
        KeyBinding::new("secondary-v", Paste, c),
        KeyBinding::new("escape", Clear, c),
        KeyBinding::new("enter", Submit, c),
    ]);
}

pub(super) enum QueryEvent {
    Capture(Vec<super::SourceInput>),
    Change(String),
    Submit,
    /// Escape: close the find bar.
    Cancel,
}
pub(super) struct QueryField {
    value: String,
    prompt: &'static str,
    anchor: usize,
    caret: usize,
    marked: Option<Range<usize>>,
    focus: FocusHandle,
    layout: Option<(Point<Pixels>, ShapedLine)>,
}
impl EventEmitter<QueryEvent> for QueryField {}
impl Focusable for QueryField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl QueryField {
    pub fn new(prompt: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            value: String::new(),
            prompt,
            anchor: 0,
            caret: 0,
            marked: None,
            focus: cx.focus_handle().tab_stop(true),
            layout: None,
        }
    }
    pub fn set(&mut self, value: &str, cx: &mut Context<Self>) {
        self.anchor = 0;
        self.caret = self.value.len();
        self.replace(None, value, cx);
    }
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.anchor = 0;
        self.caret = self.value.len();
        self.replace(None, "", cx);
    }
    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }
    fn next(&self, right: bool) -> usize {
        if right {
            self.caret
                + self.value[self.caret..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8)
        } else {
            self.value[..self.caret]
                .char_indices()
                .next_back()
                .map_or(0, |(n, _)| n)
        }
    }
    fn move_to(&mut self, pos: usize, extend: bool, cx: &mut Context<Self>) {
        self.caret = pos;
        if !extend {
            self.anchor = pos;
        }
        cx.notify();
    }
    fn step(&mut self, right: bool, extend: bool, cx: &mut Context<Self>) {
        let selection = self.selection();
        let pos = if extend || selection.is_empty() {
            self.next(right)
        } else if right {
            selection.end
        } else {
            selection.start
        };
        self.move_to(pos, extend, cx);
    }
    fn bytes(text: &str, utf16: usize) -> usize {
        let mut units = 0;
        for (byte, c) in text.char_indices() {
            if units + c.len_utf16() > utf16 {
                return byte;
            }
            units += c.len_utf16();
        }
        text.len()
    }
    fn to_bytes(&self, r: Range<usize>) -> Range<usize> {
        Self::bytes(&self.value, r.start)..Self::bytes(&self.value, r.end)
    }
    fn to_units(&self, r: Range<usize>) -> Range<usize> {
        self.value[..r.start].encode_utf16().count()..self.value[..r.end].encode_utf16().count()
    }
    fn replace(
        &mut self,
        r: Option<Range<usize>>,
        value: &str,
        cx: &mut Context<Self>,
    ) -> Range<usize> {
        let r = r
            .map(|r| self.to_bytes(r))
            .or(self.marked.take())
            .unwrap_or_else(|| self.selection());
        let value = value.replace(['\n', '\r'], " ");
        self.value.replace_range(r.clone(), &value);
        self.move_to(r.start + value.len(), false, cx);
        self.layout = None;
        cx.emit(QueryEvent::Change(self.value.clone()));
        r.start..self.caret
    }
    fn erase(&mut self, right: bool, cx: &mut Context<Self>) {
        if self.selection().is_empty() {
            self.anchor = self.next(right);
        }
        self.replace(None, "", cx);
    }
    fn copy(&self, cx: &mut App) {
        if !self.selection().is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.value[self.selection()].to_owned(),
            ));
        }
    }
    fn hit(&self, p: Point<Pixels>) -> usize {
        self.layout
            .as_ref()
            .map_or(self.value.len(), |(origin, line)| {
                line.closest_index_for_x(p.x - origin.x)
                    .min(self.value.len())
            })
    }
}

impl EntityInputHandler for QueryField {
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        adjust: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let bytes = self.to_bytes(r);
        *adjust = Some(self.to_units(bytes.clone()));
        Some(self.value[bytes].to_owned())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.to_units(self.selection()),
            reversed: self.anchor > self.caret,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|r| self.to_units(r))
    }
    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        cx.notify();
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        value: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace(r, value, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        value: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.replace(r, value, cx);
        if let Some(selected) = selected {
            self.anchor = range.start + Self::bytes(value, selected.start);
            self.caret = range.start + Self::bytes(value, selected.end);
        }
        self.marked = Some(range);
    }
    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let r = self.to_bytes(r);
        let (origin, line) = self.layout.as_ref()?;
        Some(Bounds::from_corners(
            point(origin.x + line.x_for_index(r.start), bounds.top()),
            point(origin.x + line.x_for_index(r.end), bounds.bottom()),
        ))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.value[..self.hit(p)].encode_utf16().count())
    }
}
impl Render for QueryField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let skin = crate::ui::Skin::of(cx);
        let (print, faint, ink, select) =
            (skin.c.print, skin.c.faint, skin.c.ink, skin.c.select);
        let content = canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                entity.update(cx, |field, cx| {
                    window.handle_input(
                        &field.focus,
                        ElementInputHandler::new(bounds, cx.entity()),
                        cx,
                    );
                    let focused = field.focus.is_focused(window);
                    let empty = field.value.is_empty();
                    let text = if empty {
                        field.prompt
                    } else {
                        field.value.as_str()
                    };
                    let run = TextRun {
                        len: text.len(),
                        font: window.text_style().font(),
                        color: rgb(if empty { faint } else { print }).into(),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let line = window.text_system().shape_line(
                        text.to_owned().into(),
                        px(18.),
                        &[run],
                        None,
                    );
                    let caret_x = line.x_for_index(field.caret);
                    let scroll = (caret_x - bounds.size.width + px(2.)).max(px(0.));
                    let origin = point(bounds.left() - scroll, bounds.top());
                    let selection = field.selection();
                    if focused && !selection.is_empty() {
                        let x1 = line.x_for_index(selection.start);
                        let x2 = line.x_for_index(selection.end);
                        window.paint_quad(fill(
                            Bounds::new(
                                point(origin.x + x1, origin.y),
                                size(x2 - x1, bounds.size.height),
                            ),
                            rgb(select),
                        ));
                    }
                    let _ = line.paint(origin, bounds.size.height, window, cx);
                    // The caret is the reader's, so it is in the reader's colour.
                    if focused && selection.is_empty() {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(origin.x + caret_x, origin.y + px(1.)),
                                size(px(1.5), bounds.size.height - px(2.)),
                            ),
                            rgb(ink),
                        ));
                    }
                    field.layout = Some((origin, line));
                });
            },
        )
        .h(px(24.))
        .w_full();
        div()
            .id(self.prompt)
            .track_focus(&self.focus)
            .key_context("LeafdeskQuery")
            .flex()
            .items_center()
            .h_full()
            .flex_1()
            .min_w_0()
            .cursor(CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &gpui::MouseDownEvent, w, cx| {
                    w.focus(&s.focus);
                    s.move_to(s.hit(e.position), e.modifiers.shift, cx)
                }),
            )
            .on_mouse_move(cx.listener(|s, e: &gpui::MouseMoveEvent, _, cx| {
                if e.dragging() {
                    s.move_to(s.hit(e.position), true, cx)
                }
            }))
            .on_action(cx.listener(|s, _: &Left, _, cx| s.step(false, false, cx)))
            .on_action(cx.listener(|s, _: &Right, _, cx| s.step(true, false, cx)))
            .on_action(cx.listener(|s, _: &ExtendLeft, _, cx| s.step(false, true, cx)))
            .on_action(cx.listener(|s, _: &ExtendRight, _, cx| s.step(true, true, cx)))
            .on_action(cx.listener(|s, _: &Home, _, cx| s.move_to(0, false, cx)))
            .on_action(cx.listener(|s, _: &End, _, cx| s.move_to(s.value.len(), false, cx)))
            .on_action(cx.listener(|s, _: &SelectAll, _, cx| {
                s.anchor = 0;
                s.move_to(s.value.len(), true, cx)
            }))
            .on_action(cx.listener(|s, _: &DeleteLeft, _, cx| s.erase(false, cx)))
            .on_action(cx.listener(|s, _: &DeleteRight, _, cx| s.erase(true, cx)))
            .on_action(cx.listener(|s, _: &Copy, _, cx| s.copy(cx)))
            .on_action(cx.listener(|s, _: &Cut, _, cx| {
                s.copy(cx);
                s.replace(None, "", cx);
            }))
            .on_action(cx.listener(|s, _: &Paste, _, cx| {
                // Copied files are added straight away. Text is typed in, and the find bar
                // says what it is (a link, a DOI, an ISBN) and offers the one action.
                if let Some(files) = super::clipboard_files() {
                    cx.emit(QueryEvent::Capture(files));
                } else if let Some(v) = cx.read_from_clipboard().and_then(|i| i.text()) {
                    s.replace(None, v.trim(), cx);
                }
            }))
            .on_action(cx.listener(|_, _: &Clear, _, cx| cx.emit(QueryEvent::Cancel)))
            .on_action(cx.listener(|_, _: &Submit, _, cx| cx.emit(QueryEvent::Submit)))
            .child(div().overflow_hidden().w_full().child(content))
    }
}
