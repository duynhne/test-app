use super::*;
use Act::*;
const ICONS: [&str; 17] = [
    "M10 2h4l.7 3 2 .9 2.8-1.3 2 3.4-2.4 2 .1 3.2 2.3 2-2 3.4-3-1.1-2 1L14 22h-4l-.7-3-2-1-2.8 1.3-2-3.5 2.4-2v-3.5l-2.4-2 2-3.4 3 1 2-1Z M15.5 12a3.5 3.5 0 1 0-7 0 3.5 3.5 0 1 0 7 0",
    "M4 5H20Q22 5 22 7V17Q22 19 20 19H4Q2 19 2 17V7Q2 5 4 5M6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8",
    "M2 10v4M7 6v12M12 2v20M17 7v10M22 10v4",
    "M3 19 15 7l2 2L5 21zM12 10l2 2M5 3v5M2.5 5.5h5M19 14v4M17 16h4M19 2v3M17.5 3.5h3",
    "M6 3H20V21H6Q4 21 4 19V5Q4 3 6 3M4 19q0-2 2-2H20M9 13l3-7 3 7M10 11h4",
    "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 6.5v6l4 2",
    "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 11v5M12 7.5v.3",
    "M6 9l6 6 6-6",
    "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6",
    "M4 12h16M14 6l6 6-6 6",
    "M5 6h14M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7",
    "M9 9h12v12H9zM15 6V3H3v12h3",
    "M4 12l5 5 11-11",
    "M6 10V7a6 6 0 0 1 12 0v3M4 10h16v11H4zM12 14v3",
    "M6 6l12 12M6 18 18 6",
    "M12 4v16M4 12h16",
    "M12 2v13M7 10l5 5 5-5M4 16v5h16v-5",
];
pub(crate) fn icon(i: usize, n: f32, color: u32) -> Svg {
    let data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path stroke="black" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" d="{}"/></svg>"#,
        ICONS[i]
    );
    svg()
        .data(data.as_bytes())
        .size(px(n))
        .flex_none()
        .text_color(rgb(color))
}
fn line() -> Div {
    div().flex().items_center().gap(px(8.))
}
fn col() -> Div {
    div().flex().flex_col()
}
pub(crate) fn logo(n: f32) -> Div {
    line()
        .justify_center()
        .size(px(n))
        .rounded(px(n * 0.255))
        .bg(rgb(0x6758d8))
        .child(icon(2, n * 0.65, 0xffffff))
}
#[derive(Clone, Copy)]
struct Colors {
    bg: u32,
    side: u32,
    fg: u32,
    muted: u32,
    card: u32,
    border: u32,
    selected: u32,
    hover: u32,
    accent: u32,
    off: u32,
    green: u32,
    badge: u32,
}
impl Colors {
    fn new(dark: bool) -> Self {
        if dark {
            Self {
                bg: 0x202023,
                side: 0x29292c,
                fg: 0xf4f4f8,
                muted: 0xb1b1bb,
                card: 0x303034,
                border: 0x444449,
                selected: 0x48484e,
                hover: 0x39393e,
                accent: 0xb4aaff,
                off: 0x63636a,
                green: 0x78dab0,
                badge: 0x28433b,
            }
        } else {
            Self {
                bg: 0xf9f9fb,
                side: 0xeeeef1,
                fg: 0x222228,
                muted: 0x696972,
                card: 0xffffff,
                border: 0xe1e1e6,
                selected: 0xdcdce1,
                hover: 0xe9e9ee,
                accent: 0x6050cc,
                off: 0xcacacf,
                green: 0x13794e,
                badge: 0xe5f6ed,
            }
        }
    }
}
struct Ui<'a, 'b> {
    s: &'a Desktop,
    cx: &'a Context<'b, Desktop>,
    c: Colors,
}
impl Ui<'_, '_> {
    fn click(&self, a: Act, d: Div) -> Stateful<Div> {
        let h = self.c.hover;
        d.id(SharedString::from(format!("{a:?}")))
            .cursor_pointer()
            .when(
                !matches!(
                    a,
                    Pin | Bilingual | Hold | Save | Spaces | Replace | Download(_) | Add
                ) && a != Nav(self.s.nav.index()),
                |d| d.hover(move |s| s.bg(rgb(h))),
            )
            .on_click(self.cx.listener(move |s, _, w, cx| s.act(a, w, cx)))
    }
    fn label(&self, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(12.))
            .line_height(px(17.))
            .text_color(rgb(self.c.muted))
            .child(text.into())
    }
    fn heading(&self, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(self.c.muted))
            .child(text.into())
    }
    fn card(&self, rows: Vec<Div>) -> Div {
        col()
            .flex_none()
            .bg(rgb(self.c.card))
            .border_1()
            .border_color(rgb(self.c.border))
            .rounded(px(11.))
            .px(px(15.))
            .children(rows.into_iter().enumerate().map(|(i, row)| {
                row.when(i > 0, |r| r.border_t_1().border_color(rgb(self.c.border)))
            }))
    }
    fn block(&self, title: impl Into<SharedString>, rows: Vec<Div>) -> Div {
        col()
            .flex_none()
            .gap(px(6.))
            .child(self.heading(title))
            .child(self.card(rows))
    }
    fn row(&self, name: impl Into<SharedString>, hint: &str, control: impl IntoElement) -> Div {
        let info = col()
            .flex_1()
            .min_w_0()
            .child(div().child(name.into()))
            .when(!hint.is_empty(), |d| d.child(self.label(hint.to_string())));
        line()
            .min_h(px(if hint.is_empty() { 44. } else { 58. }))
            .justify_between()
            .child(info)
            .child(control)
    }
    fn button(&self, a: Act, name: impl Into<SharedString>, primary: bool) -> Stateful<Div> {
        let d = line()
            .h(px(27.))
            .px(px(10.))
            .text_size(px(12.))
            .rounded(px(7.))
            .justify_center()
            .border_1()
            .border_color(rgb(self.c.border))
            .bg(rgb(self.c.card))
            .child(name.into());
        self.click(a, d).when(primary, |d| {
            d.bg(rgb(0x6553d5))
                .border_color(rgb(0x6553d5))
                .text_color(rgb(0xffffff))
                .hover(|s| s.bg(rgb(0x5442c5)))
        })
    }
    fn mini(&self, a: Act, i: usize) -> AnyElement {
        if self.s.confirm == Some(a) {
            return self
                .button(a, "Confirm", false)
                .text_color(rgb(0xd35454))
                .into_any_element();
        }
        self.click(
            a,
            line()
                .justify_center()
                .size(px(26.))
                .rounded(px(6.))
                .child(icon(i, 15., self.c.muted)),
        )
        .into_any_element()
    }
    fn switch(&self, a: Act, on: bool) -> Stateful<Div> {
        self.click(
            a,
            line()
                .w(px(34.))
                .h(px(20.))
                .rounded_full()
                .px(px(2.))
                .bg(rgb(if on { 0x6956da } else { self.c.off }))
                .when(on, |d| d.justify_end())
                .child(
                    div()
                        .size(px(16.))
                        .rounded_full()
                        .bg(rgb(0xffffff))
                        .shadow_sm(),
                ),
        )
        .hover(|d| d.bg(rgb(if on { 0x5645c8 } else { 0xaaaab3 })))
    }
    fn select(&self, i: usize, name: &str) -> Stateful<Div> {
        self.click(
            Menu(i),
            line()
                .min_w(px(139.))
                .max_w(px(225.))
                .justify_between()
                .h(px(27.))
                .px(px(9.))
                .bg(rgb(self.c.card))
                .border_1()
                .border_color(rgb(self.c.border))
                .rounded(px(7.))
                .text_size(px(12.))
                .child(div().truncate().child(name.to_owned()))
                .child(icon(7, 13., self.c.muted)),
        )
    }
    fn field(&self, i: usize) -> Div {
        let search = i == 0 || i == 3;
        line()
            .flex_1()
            .min_w_0()
            .px(px(9.))
            .h(px(31.))
            .bg(rgb(self.c.card))
            .rounded(px(7.))
            .border_1()
            .border_color(rgb(self.c.border))
            .when(search, |d| d.child(icon(8, 15., self.c.muted)))
            .child(div().flex_1().min_w_0().child(self.s.fields[i].clone()))
    }
    fn sidebar(&self) -> Div {
        let c = self.c;
        let mut side = col()
            .flex_none()
            .w(px(182.))
            .h_full()
            .px(px(10.))
            .bg(rgb(c.side))
            .border_r_1()
            .border_color(rgb(c.border))
            .child(
                line()
                    .h(px(65.))
                    .pl(px(10.))
                    .gap(px(10.))
                    .child(logo(28.))
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::BOLD)
                            .child("Lời"),
                    ),
            );
        for (i, &label) in SETTINGS.iter().enumerate() {
            let selected = i == self.s.nav.index();
            if i == 2 || i == 5 {
                side = side.child(div().h(px(16.)))
            }
            side = side.child(
                self.click(
                    Nav(i),
                    line()
                        .px(px(11.))
                        .gap(px(10.))
                        .h(px(34.))
                        .mb(px(2.))
                        .rounded(px(8.))
                        .text_color(rgb(if selected { c.fg } else { c.muted }))
                        .when(selected, |d| {
                            d.bg(rgb(c.selected)).font_weight(FontWeight::SEMIBOLD)
                        })
                        .child(icon(i, 17., if selected { c.accent } else { c.muted }))
                        .child(label),
                )
                .when(selected, |d| d.hover(move |s| s.bg(rgb(c.selected)))),
            );
        }
        side.child(div().flex_1())
            .child(self.button(Meeting, "Meeting captions…", false))
            .child(
                line()
                    .mx(px(9.))
                    .h(px(53.))
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .child(icon(13, 14., c.muted))
                    .child(self.label("On this device")),
            )
    }
    fn slider(&self, font: bool) -> Div {
        let p = &self.s.p;
        let (frac, txt) = if font {
            ((p.font - 12) as f32 / 20., format!("{} pt", p.font))
        } else {
            ((p.opacity - 40) as f32 / 60., format!("{}%", p.opacity))
        };
        let track = div()
            .w(px(164.))
            .h(px(4.))
            .rounded_full()
            .bg(rgb(self.c.off))
            .child(
                div()
                    .w(relative(frac))
                    .h_full()
                    .rounded_full()
                    .bg(rgb(0x6956da)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(-6.))
                    .left(px(164. * frac - 8.))
                    .size(px(16.))
                    .bg(rgb(0xffffff))
                    .rounded_full()
                    .shadow_sm()
                    .border_1()
                    .border_color(rgb(0xcfcfd6)),
            );
        let bar = line()
            .w(px(180.))
            .justify_center()
            .h(px(28.))
            .cursor_pointer()
            .child(track)
            .on_mouse_down(
                MouseButton::Left,
                self.cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                    s.drag = Some(font);
                    s.move_slider(e.position.x, w, cx)
                }),
            );
        line()
            .child(bar)
            .child(self.label(txt).w(px(40.)).text_right())
    }
    fn general(&self) -> Div {
        let p = &self.s.p;
        self.body()
            .child(self.block(
                "Input",
                vec![
                    self.row("Microphone", "", self.select(0, &p.mic)),
                    self.row(
                        "Bilingual captions",
                        "Show English alongside Vietnamese",
                        self.switch(Bilingual, p.bilingual),
                    ),
                ],
            ))
            .child(self.block(
                "Floating captions",
                vec![
                    self.row("Always on top", "", self.switch(Pin, p.pin)),
                    self.row("Font size", "", self.slider(true)),
                    self.row("Opacity", "", self.slider(false)),
                ],
            ))
            .child(self.block(
                "Appearance",
                vec![self.row("Theme", "", self.select(1, THEMES[p.theme]))],
            ))
    }
    fn body(&self) -> Div {
        col().gap(px(17.)).pb(px(18.))
    }
    fn shortcuts(&self) -> Div {
        let p = &self.s.p;
        let mut rows = vec![];
        for (i, (label, hint)) in [
            ("Voice Prompt", "Turn speech into a structured prompt"),
            ("Voice Translator", "Translate a spoken phrase"),
            ("Meeting", "Start or stop live captions"),
        ]
        .into_iter()
        .enumerate()
        {
            let recording = self.s.record == Some(i);
            let key = line()
                .min_w(px(130.))
                .justify_center()
                .h(px(30.))
                .gap(px(6.))
                .rounded(px(7.))
                .text_size(px(12.))
                .border_1()
                .border_color(rgb(if recording {
                    self.c.accent
                } else {
                    self.c.border
                }))
                .bg(rgb(self.c.bg));
            let key = if recording {
                key.text_color(rgb(self.c.accent)).child("Press keys…")
            } else {
                key.child(p.keys[i].clone())
            };
            rows.push(self.row(label, hint, self.click(Record(i), key)));
        }
        self.body()
            .child(self.block("Keyboard shortcuts", rows))
            .child(self.block(
                "Recording",
                vec![self.row(
                    "Hold to talk",
                    "Release to finish. Turn off for tap to toggle.",
                    self.switch(Hold, p.hold),
                )],
            ))
            .child(
                line()
                    .justify_between()
                    .child(self.label("Click a shortcut to edit. Press Esc to cancel."))
                    .child(self.button(Reset, "Restore Defaults", false)),
            )
            .child(self.label("Shortcuts are saved here. System-wide activation is pending."))
    }
    fn models(&self) -> Div {
        let s = self.s;
        let mut rows = vec![];
        for (i, pack) in packs::catalog().iter().enumerate() {
            let mut actions = line();
            if let Some((_, pct)) = s.progress.filter(|(j, _)| *j == i) {
                actions = actions
                    .child(
                        div()
                            .w(px(92.))
                            .rounded_full()
                            .h(px(5.))
                            .bg(rgb(self.c.off))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(rgb(self.c.accent))
                                    .w(relative(pct as f32 / 100.)),
                            ),
                    )
                    .child(self.label(format!("{pct}%")));
            } else if s.checking {
                actions = actions.child(self.label("Verifying…"))
            } else if s.ready[i] {
                if i == 2 || s.p.active == Some(i) {
                    let badge = line()
                        .gap(px(4.))
                        .text_size(px(11.))
                        .text_color(rgb(self.c.green))
                        .bg(rgb(self.c.badge))
                        .px(px(8.))
                        .h(px(23.))
                        .rounded_full()
                        .child(icon(12, 13., self.c.green))
                        .child(if i == 2 { "Installed" } else { "Active" });
                    actions = actions.child(badge);
                    if i != 2 {
                        actions = actions.child(self.button(Activate(i), "Disable", false))
                    }
                } else {
                    actions = actions.child(self.button(Activate(i), "Activate", false))
                }
                if s.p.can_remove(i) {
                    actions = actions.child(if s.confirm == Some(Uninstall(i)) {
                        self.button(Uninstall(i), "Confirm", false)
                    } else {
                        self.button(Uninstall(i), "Remove", false)
                    })
                }
            } else if s.progress.is_none() {
                actions = actions.child(self.button(Download(i), "Download", true))
            } else {
                actions = actions.child(self.label("Not installed"))
            }
            let hint = format!(
                "{}   ·   {:.1} MiB",
                ["EN / RU / UK", "VI", "Voice activity detection"][i],
                pack.bytes as f64 / 1048576.
            );
            rows.push(self.row(["English", "Vietnamese", "Silero VAD"][i], &hint, actions))
        }
        let vad = rows.pop().unwrap();
        self.body()
            .child(self.card(vec![
                    line()
                        .h(px(64.))
                        .gap(px(12.))
                        .child(
                            line()
                                .size(px(35.))
                                .rounded(px(9.))
                                .bg(rgb(self.c.side))
                                .justify_center()
                                .child(icon(2, 22., self.c.accent)),
                        )
                        .child(
                            col()
                                .flex_1()
                                .child(div().font_weight(FontWeight::SEMIBOLD).child("TinyASR"))
                                .child(self.label("On-device speech recognition")),
                        )
                        .child(self.label("Local CPU")),
                ]))
            .child(self.block("Language packs", rows))
            .child(self.block("Required component", vec![vad]))
            .child(
                self.label(
                    "Sizes show the download. Install Silero VAD before activating a language.",
                ),
            )
    }
    fn cleanup(&self) -> Div {
        let p = &self.s.p;
        let text = self.s.text(4, self.cx);
        let cleaned = p.clean(&text);
        self.body()
            .child(self.block(
                "Text rules",
                vec![
                    self.row(
                        "Normalize spacing",
                        "Remove extra spaces and line breaks",
                        self.switch(Spaces, p.spaces),
                    ),
                    self.row(
                        "Apply vocabulary",
                        &format!("Use {} custom replacement rules", p.words.len()),
                        self.switch(Replace, p.replace),
                    ),
                ],
            ))
            .child(self.block(
                "Voice Prompt",
                vec![
                        self.row("Prompt template", "", self.select(2, TEMPLATES[p.template])),
                        div()
                            .py(px(10.))
                            .child(self.label(loi_core::TEMPLATES[p.template].1.trim())),
                    ],
            ))
            .child(
                col()
                    .gap(px(7.))
                    .child(
                        line()
                            .justify_between()
                            .child(self.heading("Live preview"))
                            .child(self.button(CopyPrompt, "Copy Prompt", false)),
                    )
                    .child(self.card(vec![
                            line()
                                .h(px(49.))
                                .child(self.label("Before").w(px(58.)))
                                .child(self.field(4)),
                            line()
                                .h(px(42.))
                                .child(self.label("After").w(px(58.)))
                                .child(
                                    div()
                                        .flex_1()
                                        .truncate()
                                        .text_color(rgb(self.c.accent))
                                        .child(cleaned),
                                ),
                        ])),
            )
    }
    fn vocabulary(&self) -> Div {
        let p = &self.s.p;
        let matches = p.match_words(&self.s.text(0, self.cx));
        let count = matches.len();
        let mut rows = vec![
            line()
                .h(px(34.))
                .child(self.heading("Spoken phrase").flex_1())
                .child(div().w(px(18.)))
                .child(self.heading("Replace with").flex_1())
                .child(div().w(px(26.))),
        ];
        for i in matches {
            let (a, b) = &p.words[i];
            rows.push(
                line()
                    .h(px(40.))
                    .child(div().flex_1().truncate().child(a.clone()))
                    .child(icon(9, 18., self.c.muted))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(b.clone()),
                    )
                    .child(self.mini(Remove(i), 10)),
            );
        }
        if count == 0 {
            rows.push(
                line()
                    .h(px(52.))
                    .justify_center()
                    .child(self.label("No matching phrases")),
            )
        }
        self.body()
            .child(
                line()
                    .child(self.field(0))
                    .child(self.button(Import, "Import", false))
                    .child(self.button(Export, "Export", false)),
            )
            .child(
                col()
                    .gap(px(7.))
                    .child(self.heading("Add a replacement"))
                    .child(
                        line()
                            .child(self.field(1))
                            .child(icon(9, 18., self.c.muted))
                            .child(self.field(2))
                            .child(self.button(Add, "Add", true)),
                    ),
            )
            .child(self.card(rows))
            .child(self.label(format!(
                "{count} rules   ·   Exact phrases, longest match first"
            )))
    }
    fn history(&self) -> Div {
        let p = &self.s.p;
        let mut body = self
            .body()
            .child(self.card(vec![self.row(
                "Save text history",
                "Stored locally. Audio is never saved.",
                self.switch(Save, p.save_text),
            )]))
            .child(line().child(self.field(3)).when(p.save_text, |d| {
                d.child(self.button(Paste, "Add from Clipboard", false))
            }));
        let ids = p.match_history(&self.s.text(3, self.cx));
        if ids.is_empty() {
            return body.child(
                col()
                    .items_center()
                    .mt(px(52.))
                    .gap(px(10.))
                    .child(icon(5, 30., self.c.muted))
                    .child(if p.entries.is_empty() {
                        "No saved text"
                    } else {
                        "No matching entries"
                    })
                    .child(self.label(if !p.save_text {
                        "Enable history to add text from your clipboard."
                    } else {
                        "Try another search or add text from your clipboard."
                    })),
            );
        }
        for group in ids.chunk_by(|&a, &b| p.entries[a].0 == p.entries[b].0) {
            let mut rows = vec![];
            for &i in group {
                rows.push(
                    line()
                        .min_h(px(49.))
                        .py(px(9.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(p.entries[i].1.clone()),
                        )
                        .child(self.mini(Copy(i), 11))
                        .child(self.mini(Delete(i), 10)),
                )
            }
            body = body.child(self.block(p.entries[group[0]].0.clone(), rows))
        }
        body
    }
    fn about(&self) -> Div {
        self.body()
            .child(
                col()
                    .items_center()
                    .mt(px(2.))
                    .mb(px(5.))
                    .gap(px(8.))
                    .child(logo(66.))
                    .child(
                        div()
                            .text_size(px(23.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::BOLD)
                            .child("Lời"),
                    )
                    .child(self.label(format!("Version {VERSION}   ·   Personal edition"))),
            )
            .child(self.card(vec![
                self.row(
                    "Software updates",
                    "Choose a local release.json to compare versions.",
                    self.button(Check, "Check for Updates…", false),
                ),
                self.row(
                    "Open source licenses",
                    "GPUI, TinyASR and dependencies",
                    self.button(
                        Licenses,
                        if self.s.licenses {
                            "Hide Licenses"
                        } else {
                            "View Licenses"
                        },
                        false,
                    ),
                ),
            ]))
            .when(self.s.licenses, |d| {
                d.child(self.card(vec![
                        div()
                            .py(px(12.))
                            .child(self.label(include_str!("../../../THIRD_PARTY.md"))),
                        div().py(px(12.)).child(
                            self.label(include_str!("../../../docs/licenses/GPUI-APACHE.txt")),
                        ),
                    ]))
            })
            .child(self.block(
                "Build information",
                vec![
                    self.row("Speech engine", "", self.label("TinyASR   ·   c2e03f26")),
                    self.row("Desktop", "", self.label("Rust   ·   GPUI 0.3.0")),
                ],
            ))
    }
    fn menu(&self, i: usize) -> Div {
        let opts = match i {
            0 => self.s.devices.clone(),
            1 => THEMES.iter().map(ToString::to_string).collect(),
            _ => TEMPLATES.iter().map(ToString::to_string).collect(),
        };
        let selected = match i {
            0 => opts.iter().position(|x| x == &self.s.p.mic).unwrap_or(0),
            1 => self.s.p.theme,
            _ => self.s.p.template,
        };
        let mut list = col()
            .p(px(5.))
            .w(px(235.))
            .rounded(px(10.))
            .bg(rgb(self.c.card))
            .border_1()
            .border_color(rgb(self.c.border))
            .shadow_lg()
            .id("options")
            .max_h(px(278.))
            .overflow_y_scroll();
        for (j, name) in opts.into_iter().enumerate() {
            list = list.child(
                self.click(
                    Pick(i, j),
                    line()
                        .h(px(30.))
                        .px(px(9.))
                        .rounded(px(6.))
                        .justify_between()
                        .child(div().truncate().child(name))
                        .when(selected == j, |d| d.child(icon(12, 15., self.c.accent))),
                ),
            )
        }
        if i == 0 {
            list = list.child(self.button(Refresh, "Refresh Devices", false))
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                self.cx.listener(|s, _, w, cx| s.act(Dismiss, w, cx)),
            )
            .child(
                div()
                    .absolute()
                    .right(px(42.))
                    .when(i == 0, |d| d.top(px(125.)))
                    .when(i == 1, |d| d.bottom(px(78.)))
                    .when(i == 2, |d| d.top(px(210.)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(list),
            )
    }
}
impl Desktop {
    fn move_slider(&mut self, x: Pixels, w: &Window, cx: &mut Context<Self>) {
        if let Some(font) = self.drag {
            // Content padding + card border and padding + value, gap, half thumb.
            let start = w.viewport_size().width - px(28. + 16. + 40. + 8. + 8. + 164.);
            self.p.slide(font, (x - start) / px(164.));
            cx.notify()
        }
    }
    fn finish_slider(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            self.persist();
            cx.notify()
        }
    }
}
impl Render for Desktop {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.p.theme == 2
            || self.p.theme == 0
                && matches!(
                    w.appearance(),
                    WindowAppearance::Dark | WindowAppearance::VibrantDark
                );
        let c = Colors::new(dark);
        let ui = Ui { s: self, cx, c };
        let i = self.nav.index();
        let body = match i {
            0 => ui.general(),
            1 => ui.shortcuts(),
            2 => ui.models(),
            3 => ui.cleanup(),
            4 => ui.vocabulary(),
            5 => ui.history(),
            _ => ui.about(),
        };
        let note = if self.locked {
            "Invalid settings file. Saving disabled."
        } else {
            &self.notice
        };
        let title = line()
            .h(px(68.))
            .flex_none()
            .justify_between()
            .child(
                div()
                    .text_size(px(22.))
                    .line_height(px(29.))
                    .font_weight(FontWeight::BOLD)
                    .child(self.title()),
            )
            .when(!note.is_empty(), |d| {
                d.child(
                    ui.label(note.to_owned())
                        .text_color(rgb(c.accent))
                        .max_w(px(300.)),
                )
                .child(ui.mini(Dismiss, 14))
            });
        let panel = col()
            .h_full()
            .flex_1()
            .min_w_0()
            .px(px(28.))
            .child(title)
            .child(
                div()
                    .id(("pane", i))
                    .flex_1()
                    .overflow_y_scroll()
                    .child(body),
            );
        line()
            .gap_0()
            .size_full()
            .relative()
            .bg(rgb(c.bg))
            .text_color(rgb(c.fg))
            .text_size(px(13.))
            .line_height(px(18.))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, w, cx| {
                if e.pressed_button == Some(MouseButton::Left) {
                    s.move_slider(e.position.x, w, cx)
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::finish_slider))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::finish_slider))
            .child(ui.sidebar())
            .child(panel)
            .when_some(self.dropdown, |d, i| d.child(ui.menu(i)))
    }
}
