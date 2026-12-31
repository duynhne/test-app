use super::*;
use crate::views::logo;
const WHITE: u32 = 0xf8f8fc;
const SUB: u32 = 0xc2c2cb;
const ACCENT: u32 = 0x7863eb;
const ICONS: [&str; 8] = [
    "M8 5v14M16 5v14",
    "M6 4l13 8-13 8Z",
    "M8 3h8M9 3v6l-4 5h14l-4-5V3M12 14v7",
    "M4 12h.3M12 12h.3M20 12h.3",
    "M12 2l3 6.5 7 1-5 5 1.2 7-6.2-3.3-6.2 3.3 1.2-7-5-5 7-1Z",
    "M9 9h12v12H9zM15 6V3H3v12h3",
    "M6 6l12 12M6 18 18 6",
    "M5 5H19V19H5Z",
];
fn glyph(i: usize, color: u32, fill: bool) -> Svg {
    svg().data(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path stroke="black" stroke-linecap="round" stroke-linejoin="round" stroke-width="{}" fill="{}" d="{}"/></svg>"#,if i==0||i==3{3.8}else{1.8},if fill{"black"}else{"none"},ICONS[i]).as_bytes()).size(px(18.)).text_color(rgb(color))
}
fn grip() -> Div {
    div()
        .w(px(34.))
        .h(px(4.))
        .rounded_full()
        .bg(rgba(0xffffff45))
}
fn row() -> Div {
    div().flex().items_center()
}
fn col() -> Div {
    div().flex().flex_col()
}
fn sub(t: impl Into<SharedString>) -> Div {
    div()
        .text_color(rgb(SUB))
        .text_size(px(12.))
        .line_height(px(17.))
        .child(t.into())
}
fn button(a: PanelAction, cx: &Context<Caption>) -> Stateful<Div> {
    row()
        .id(SharedString::from(format!("{a:?}")))
        .cursor_pointer()
        .flex_none()
        .justify_center()
        .rounded(px(7.))
        .h(px(28.))
        .min_w(px(30.))
        .hover(|d| d.bg(rgba(0xffffff22)))
        .on_click(cx.listener(move |s, _, w, cx| s.act(a, w, cx)))
}
fn text_btn(a: PanelAction, t: &'static str, cx: &Context<Caption>) -> Stateful<Div> {
    button(a, cx).px(px(10.)).bg(rgba(0xffffff14)).child(t)
}
impl Caption {
    fn dual(&self) -> bool {
        self.live.meeting.config().view == View::Bilingual
    }
    fn status(&self) -> &'static str {
        if self.problem == Some(pipeline::PICKER_CANCELLED) && self.recoverable() {
            "Cancelled"
        } else if self.recoverable() {
            "No audio"
        } else if self.live.stopped {
            "Ended"
        } else if self.draining.is_some() {
            "Ending"
        } else if self.live.paused {
            "Paused"
        } else if self.quiet {
            "Silent"
        } else if !self.started {
            "Starting"
        } else {
            "Live"
        }
    }
    fn draft_line(&self) -> Option<&str> {
        let draft = self.live.meeting.draft(Source::Remote);
        (self.dual() && !draft.is_empty() && !self.live.meeting.segments().is_empty())
            .then_some(draft)
    }
    fn caption(&self) -> (String, String, Option<u64>) {
        let m = &self.live.meeting;
        let draft = m.draft(Source::Remote);
        let last = m.segments().last();
        if let Some(s) = last {
            let vi = s.vi.clone().unwrap_or_else(|| {
                if self.dual() {
                    if self.live.stopped || self.problem.is_some() {
                        "English only".into()
                    } else {
                        "Translating…".into()
                    }
                } else {
                    format!("[EN] {}", s.original)
                }
            });
            return (s.original.clone(), vi, Some(s.id));
        }
        if !draft.is_empty() {
            return (String::new(), format!("[EN] {draft}"), None);
        }
        let info = if self.live.stopped {
            "No finalized captions"
        } else if self.live.paused {
            "Paused"
        } else if self.started {
            "Listening for English…"
        } else {
            "Confirm the same app in the macOS sharing picker…"
        };
        (String::new(), info.to_owned(), None)
    }
    fn banner(&self) -> Option<String> {
        if !self.notice.is_empty() {
            Some(self.notice.clone())
        } else {
            self.problem.map(str::to_string).or_else(|| {
                (self.quiet && !self.live.stopped && !self.live.paused).then(|| {
                    "No sound detected. Play a video and unmute the selected app.".to_owned()
                })
            })
        }
    }
    pub(crate) fn height(&self, w: &Window) -> u32 {
        if self.setup {
            return 346;
        }
        if self.recoverable() {
            return 108;
        }
        let note = if self.banner().is_some() { 24 } else { 0 };
        if self.menu == Menu::Review {
            return 362 + note;
        }
        let (en, vi, _) = self.caption();
        let f = self.live.meeting.config().font;
        let available = (w.viewport_size().width.as_f32() - 116.).max(300.);
        let lines = |s: &str, pt: u8| {
            (s.chars().count() as f32 * pt as f32 * 0.59 / available).ceil() as usize
        };
        let n = lines(&vi, f).max(if self.dual() {
            lines(&en, f.saturating_sub(4))
        } else {
            1
        });
        self.live.height(self.toolbar, n)
            + if self.draft_line().is_some() { 25 } else { 0 }
            + note
            + if self.menu == Menu::None { 0 } else { 48 }
    }
    fn setup_ui(&self, cx: &Context<Self>) -> Div {
        let mut list = col()
            .flex_1()
            .min_h_0()
            .id("apps")
            .overflow_y_scroll()
            .gap(px(3.));
        for (i, t) in self.targets.iter().enumerate() {
            list = list.child(
                button(Select(i), cx)
                    .px(px(10.))
                    .justify_between()
                    .h(px(31.))
                    .when(self.selection == Some(i), |d| d.bg(rgb(0x5245aa)))
                    .gap(px(10.))
                    .child(
                        div()
                            .size(px(12.))
                            .flex_none()
                            .rounded_full()
                            .border_1()
                            .border_color(rgba(0xffffff65))
                            .when(self.selection == Some(i), |d| {
                                d.border_3().border_color(rgb(WHITE)).bg(rgb(ACCENT))
                            }),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(t.name.clone()))
                    .child(sub(t.bundle.clone()).max_w(px(218.)).truncate()),
            )
        }
        if self.targets.is_empty() {
            list = list.child(
                sub(if self.loading {
                    "Finding apps…"
                } else {
                    "No source found. Open a browser or meeting app and refresh."
                })
                .mt(px(28.)),
            )
        }
        let heading = row()
            .flex_1()
            .h(px(30.))
            .gap(px(10.))
            .cursor_move()
            .on_mouse_down(MouseButton::Left, panel::begin_drag)
            .child(logo(25.))
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Meeting captions"),
            )
            .child(div().flex_1())
            .child(grip())
            .child(div().flex_1());
        let footer = row()
            .gap(px(10.))
            .child(
                sub(if self.loading {
                    "Checking speech models…"
                } else if self.ready {
                    "English · Silero VAD ready"
                } else {
                    "Install English + Silero VAD, then refresh."
                })
                .text_color(rgb(if self.ready { 0x89ddad } else { 0xf1cf90 }))
                .min_w_0()
                .truncate(),
            )
            .child(div().flex_1())
            .child(sub(if self.dual() { "EN + VI" } else { "VI" }))
            .when(self.can_start(), |d| {
                d.child(text_btn(Start, "Start captions", cx).bg(rgb(ACCENT)))
            })
            .when(!self.can_start(), |d| {
                d.child(
                    row()
                        .h(px(28.))
                        .rounded(px(7.))
                        .px(px(10.))
                        .bg(rgba(0xffffff12))
                        .text_color(rgb(0xa3a3b0))
                        .child("Start captions"),
                )
            });
        col()
            .size_full()
            .p(px(18.))
            .gap(px(12.))
            .child(
                row()
                    .gap(px(10.))
                    .child(heading)
                    .child(text_btn(Refresh, "Refresh", cx))
                    .child(button(Close, cx).child(glyph(6, WHITE, false))),
            )
            .child(sub(
                "Select an app, then confirm it in macOS. Browser audio can include other tabs.",
            ))
            .child(list)
            .child(sub(
                "Get consent before starting. Microphone off. No audio saved.",
            ))
            .child(footer)
    }
    fn failure(&self, cx: &Context<Self>) -> Div {
        let name = self
            .selection
            .and_then(|i| self.targets.get(i))
            .map_or("", |t| &t.name);
        col()
            .size_full()
            .px(px(16.))
            .gap(px(4.))
            .child(
                row()
                    .h(px(46.))
                    .gap(px(8.))
                    .child(
                        row()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .gap(px(10.))
                            .cursor_move()
                            .on_mouse_down(MouseButton::Left, panel::begin_drag)
                            .child(logo(24.))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(
                                if self.status() == "Cancelled" {
                                    "Sharing cancelled"
                                } else {
                                    "Couldn’t start captions"
                                },
                            ))
                            .child(sub(name.to_owned()).min_w_0().flex_1().truncate()),
                    )
                    .child(text_btn(ChooseApp, "Choose app", cx).bg(rgb(ACCENT)))
                    .child(button(Discard, cx).child(glyph(6, WHITE, false))),
            )
            .child(
                div()
                    .text_color(rgb(0xf1cf90))
                    .cursor_move()
                    .on_mouse_down(MouseButton::Left, panel::begin_drag)
                    .child(self.problem.unwrap_or("Check the selected app.")),
            )
    }
    fn header(&self, cx: &Context<Self>) -> Div {
        let dot = if self.live.paused || self.draining.is_some() {
            0xf6bb52
        } else if self.live.stopped {
            SUB
        } else if self.quiet {
            0xf6bb52
        } else {
            0x67d99a
        };
        let mark = row()
            .w(px(118.))
            .h_full()
            .flex_none()
            .gap(px(9.))
            .child(logo(24.))
            .child(div().size(px(8.)).rounded_full().bg(rgb(dot)))
            .child(self.status())
            .cursor_move()
            .on_mouse_down(MouseButton::Left, panel::begin_drag);
        let mut tabs = row().p(px(2.)).bg(rgba(0xffffff13)).rounded_full();
        for (b, label, width) in [(true, "EN + VI", 66.), (false, "VI", 42.)] {
            tabs = tabs.child(
                button(Mode(b), cx)
                    .w(px(width))
                    .h(px(23.))
                    .rounded_full()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(self.dual() == b, |d| d.bg(rgb(ACCENT)))
                    .child(label),
            )
        }
        let source = self
            .selection
            .and_then(|i| self.targets.get(i))
            .map_or("", |t| &t.name);
        row()
            .h(px(44.))
            .flex_none()
            .border_b_1()
            .border_color(rgba(0xffffff24))
            .child(mark)
            .child(tabs)
            .child(
                row()
                    .px(px(12.))
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .when(source.is_empty(), |d| d.justify_center().child(grip()))
                    .when(!source.is_empty(), |d| {
                        d.child(sub(source.to_owned()).min_w_0().truncate())
                    })
                    .cursor_move()
                    .on_mouse_down(MouseButton::Left, panel::begin_drag),
            )
            .child(
                row()
                    .gap(px(6.))
                    .child(if self.live.stopped {
                        button(Close, cx).child(glyph(6, WHITE, false))
                    } else {
                        button(Pause, cx).child(glyph(
                            if self.live.paused { 1 } else { 0 },
                            WHITE,
                            self.live.paused,
                        ))
                    })
                    .child(button(Pin, cx).child(glyph(
                        2,
                        if self.live.pinned { 0xb5aaff } else { SUB },
                        self.live.pinned,
                    )))
                    .child(
                        button(AppearanceControls, cx)
                            .text_size(px(15.))
                            .child("Aa"),
                    )
                    .child(button(More, cx).child(glyph(3, WHITE, false))),
            )
    }
    fn tools(&self, id: u64, cx: &Context<Self>) -> Div {
        let marked = self.live.meeting.segments()[(id - 1) as usize].marked;
        row()
            .gap(px(6.))
            .flex_none()
            .child(button(Mark(id), cx).child(glyph(
                4,
                if marked { 0xffd367 } else { WHITE },
                marked,
            )))
            .child(button(Copy(id), cx).child(glyph(5, WHITE, false)))
    }
    fn extras(&self, cx: &Context<Self>) -> Div {
        let c = self.live.meeting.config();
        let band = row()
            .flex_none()
            .h(px(48.))
            .gap(px(6.))
            .border_t_1()
            .border_color(rgba(0xffffff24));
        match self.menu {
            Menu::AppearanceControls => band
                .child(sub("Font"))
                .child(text_btn(FontStep(-1), "−", cx))
                .child(format!("{} pt", c.font))
                .child(text_btn(FontStep(1), "+", cx))
                .child(div().flex_1())
                .child(sub("Opacity"))
                .child(text_btn(Opacity(-5), "−", cx))
                .child(format!("{}%", c.opacity))
                .child(text_btn(Opacity(5), "+", cx))
                .child(div().flex_1())
                .child(text_btn(Back, "Done", cx)),
            Menu::More => band
                .child(text_btn(Review, "Transcript", cx))
                .child(div().flex_1())
                .child(sub("Export"))
                .child(text_btn(Export(0), "MD", cx))
                .child(text_btn(Export(1), "TXT", cx))
                .child(text_btn(Export(2), "SRT", cx))
                .child(div().flex_1())
                .child(
                    if self.live.stopped {
                        text_btn(Close, "Close", cx)
                    } else {
                        text_btn(Stop, "Stop meeting", cx)
                    }
                    .text_color(rgb(0xffaaa7)),
                ),
            Menu::Close => band
                .child(sub("Close and discard unsaved captions?"))
                .child(div().flex_1())
                .child(text_btn(Back, "Cancel", cx))
                .child(text_btn(Discard, "Discard", cx).text_color(rgb(0xffaaa7))),
            _ => div(),
        }
    }
    fn transcript(&self, cx: &Context<Self>) -> Div {
        let lines = self.live.meeting.segments();
        let at = self.live.current().unwrap_or_default() as usize;
        let mut items = col()
            .id(("history", at))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if at == 0 {
            items = items.child(sub("Waiting for the first finalized sentence…").mt(px(20.)))
        }
        for i in (at.saturating_sub(4)..at).rev() {
            let s = &lines[i];
            let t = s.start_ms / 1000;
            let text = self.live.meeting.copy_line(s.id).unwrap_or_default();
            items = items.child(
                row()
                    .flex_none()
                    .gap(px(12.))
                    .min_h(px(60.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(rgba(0xffffff16))
                    .child(sub(format!("{:02}:{:02}", t / 60, t % 60)))
                    .child(div().flex_1().min_w_0().child(text))
                    .child(self.tools(s.id, cx)),
            )
        }
        col().flex_1().min_h_0().child(items).child(
            row()
                .gap(px(7.))
                .h(px(48.))
                .child(text_btn(Older, "Older", cx))
                .child(text_btn(Newer, "Newer", cx))
                .child(sub(format!("{at} / {}", lines.len())))
                .child(div().flex_1())
                .child(
                    text_btn(
                        Back,
                        if self.live.stopped {
                            "Back"
                        } else {
                            "Back to Live"
                        },
                        cx,
                    )
                    .bg(rgb(ACCENT)),
                ),
        )
    }
}
impl Render for Caption {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.live.meeting.config().font as f32;
        let alpha = if self.setup {
            250
        } else {
            self.live.meeting.config().opacity as u32 * 255 / 100
        };
        let root = col()
            .size_full()
            .rounded(px(16.))
            .overflow_hidden()
            .border_1()
            .border_color(rgba(0xffffff43))
            .bg(rgba(0x21212700 | alpha))
            .text_color(rgb(WHITE))
            .text_size(px(13.))
            .line_height(px(18.))
            .on_mouse_move(cx.listener(|s, _, _, cx| {
                let hidden = !s.toolbar;
                s.wake();
                if hidden {
                    cx.notify()
                }
            }));
        if self.setup {
            return root.child(self.setup_ui(cx));
        }
        if self.recoverable() {
            return root.child(self.failure(cx));
        }
        let mut content = root
            .px(px(16.))
            .when(self.toolbar, |d| d.child(self.header(cx)));
        if let Some(msg) = self.banner() {
            content = content.child(sub(msg).h(px(24.)).pt(px(4.)).text_color(rgb(0xe3c690)))
        }
        if self.menu == Menu::Review {
            return content.child(self.transcript(cx));
        }
        let (en, vi, id) = self.caption();
        let mut text = col()
            .flex_1()
            .min_w_0()
            .gap(px(2.))
            .id("captions")
            .cursor_move()
            .on_mouse_down(MouseButton::Left, panel::begin_drag)
            .max_h_full()
            .overflow_y_scroll();
        if self.dual() && !en.is_empty() {
            text = text.child(
                div()
                    .text_size(px(f - 4.))
                    .line_height(px(f + 2.))
                    .text_color(rgb(SUB))
                    .child(en),
            )
        }
        text = text.child(
            div()
                .text_size(px(f))
                .line_height(px(f + 7.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(vi),
        );
        let body = row()
            .flex_1()
            .min_h_0()
            .gap(px(10.))
            .child(text)
            .when_some(id.filter(|_| self.toolbar), |d, id| {
                d.child(self.tools(id, cx))
            })
            .on_scroll(cx.listener(|s, e: &ScrollEvent, w, cx| {
                if e.delta.pixel_delta(px(20.)).y > px(0.)
                    && s.elapsed.saturating_sub(s.scroll_at) > 300
                    && !s.live.meeting.segments().is_empty()
                {
                    s.scroll_at = s.elapsed;
                    s.act(Review, w, cx)
                }
            }));
        content
            .child(body)
            .when_some(self.draft_line(), |d, t| {
                d.child(
                    sub(format!("EN   {t}"))
                        .h(px(25.))
                        .truncate()
                        .text_color(rgb(0xb9b4ea)),
                )
            })
            .child(self.extras(cx))
    }
}
#[cfg(test)]
mod tests {
    use super::{Caption, Prefs, Source};
    #[test]
    fn partial_never_pairs_with_old_translation() {
        let mut s = Caption::demo(Prefs::default());
        s.live.meeting.partial(Source::Remote, "Are we").unwrap();
        let (en, vi, id) = s.caption();
        assert!(en.contains("rollout") && vi.contains("triển khai") && id == Some(1));
        assert_eq!(s.draft_line(), Some("Are we"));
    }
}

#[cfg(test)]
mod picker_tests {
    use super::{Caption, Prefs};
    use crate::pipeline::Message;
    #[test]
    fn picker_hint_stops_after_first_frame() {
        let mut s = Caption::new(Prefs::default());
        s.setup = false;
        assert!(s.caption().1.contains("macOS"));
        s.message(Message::Ready(0, 150));
        assert!(!s.caption().1.contains("macOS"));
    }
    #[test]
    fn cancelled_capture_is_not_a_system_settings_failure() {
        let mut s = Caption::new(Prefs::default());
        s.setup = false;
        s.message(Message::Ended(
            0,
            Some(crate::pipeline::capture_issue(Some(10), false)),
        ));
        s.finish();
        assert!(s.recoverable());
        assert_eq!(s.status(), "Cancelled");
        assert!(s.live.meeting.segments().is_empty());
    }
}
