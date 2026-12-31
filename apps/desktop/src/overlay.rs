//! GPUI meeting panel. All mutations run on the event thread.
use super::*;
use crate::pipeline::{self, Message, Target, Workers};
#[cfg(test)]
use loi_core::live::Cue;
use loi_core::{
    Format, Source, View,
    live::{Event, Live},
};
use std::time::Instant;
mod surface;
#[derive(Clone, Copy, Debug, PartialEq)]
enum Menu {
    None,
    AppearanceControls,
    More,
    Review,
    Close,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PanelAction {
    Select(usize),
    Start,
    Close,
    Discard,
    Refresh,
    ChooseApp,
    Mode(bool),
    Pause,
    Pin,
    AppearanceControls,
    More,
    Mark(u64),
    Copy(u64),
    Review,
    Older,
    Newer,
    Back,
    FontStep(i8),
    Opacity(i8),
    Export(usize),
    Stop,
}
use self::PanelAction::*;
pub struct Caption {
    pub live: Live,
    prefs: Prefs,
    dir: PathBuf,
    pub(crate) targets: Vec<Target>,
    pub(crate) selection: Option<usize>,
    loading: bool,
    ready: bool,
    pub(crate) setup: bool,
    quiet: bool,
    workers: Option<Workers>,
    epoch: Instant,
    pub(crate) elapsed: u64,
    offset: u64,
    started: bool,
    draining: Option<u64>,
    ended: bool,
    pending: usize,
    #[cfg(test)]
    next: u64,
    menu: Menu,
    toolbar: bool,
    desired: u32,
    notice: String,
    notice_until: u64,
    problem: Option<&'static str>,
    scroll_at: u64,
}
pub fn open(prefs: Prefs, dir: PathBuf, cx: &mut App) {
    if let Some(existing) = cx
        .windows()
        .into_iter()
        .find_map(|win| win.downcast::<Caption>())
    {
        let _ = existing.update(cx, |s, w, cx| {
            s.wake();
            w.activate_window();
            cx.notify()
        });
        return;
    }
    let h = 346.;
    let mut bounds = Bounds::centered(None, size(px(680.), px(h)), cx);
    if let Some(display) = cx.primary_display() {
        bounds.origin.y = display.bounds().bottom() - px(112. + h);
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        focus: false,
        show: true,
        window_background: WindowBackgroundAppearance::Transparent,
        kind: WindowKind::PopUp,
        is_movable: true,
        is_resizable: true,
        app_owns_titlebar_drag: true,
        window_min_size: Some(size(px(520.), px(52.))),
        ..Default::default()
    };
    cx.open_window(options, move |w, cx| {
        cx.new(move |cx| {
            let mut s = Caption::new(prefs);
            s.dir = dir;
            s.refresh(cx);
            panel::set(w, s.live.pinned, h);
            cx.spawn_in(w, async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(60))
                        .await;
                    if this.update_in(cx, |s, w, cx| s.tick(w, cx)).is_err() {
                        break;
                    }
                }
            })
            .detach();
            s
        })
    })
    .detach_and_log_err(cx);
}
impl Caption {
    pub(crate) fn new(mut prefs: Prefs) -> Self {
        prefs.entries.clear();
        static SESSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let mut live = Live::new(SESSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        live.pinned = prefs.pin;
        live.meeting.style(prefs.font, prefs.opacity);
        if !prefs.bilingual {
            live.meeting.set_view(View::Vietnamese)
        }
        Self {
            prefs,
            dir: PathBuf::new(),
            live,
            targets: vec![],
            selection: None,
            loading: false,
            ready: false,
            setup: true,
            quiet: false,
            workers: None,
            epoch: Instant::now(),
            elapsed: 0,
            offset: 0,
            started: false,
            draining: None,
            ended: false,
            pending: 0,
            #[cfg(test)]
            next: 0,
            menu: Menu::None,
            toolbar: true,
            desired: 0,
            notice: String::new(),
            notice_until: 0,
            problem: None,
            scroll_at: 0,
        }
    }
    #[cfg(test)]
    pub fn demo(p: Prefs) -> Self {
        let mut s = Self::new(p);
        s.setup = false;
        s.started = true;
        s.advance();
        s
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        self.selection = None;
        self.targets.clear();
        let models = self.dir.join("models");
        cx.spawn(async move |this, cx| {
            let (list, ready) = cx
                .background_executor()
                .spawn(async move {
                    let state = installed(&models);
                    (pipeline::list(), state[0] && state[2])
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.targets = list;
                s.ready = ready;
                s.loading = false;
                cx.notify()
            });
        })
        .detach()
    }
    fn can_start(&self) -> bool {
        self.setup
            && self.ready
            && !self.loading
            && self.selection.is_some_and(|i| i < self.targets.len())
    }
    fn recoverable(&self) -> bool {
        self.live.stopped && self.live.meeting.segments().is_empty() && self.problem.is_some()
    }
    fn reset_empty(&mut self) -> bool {
        if !self.recoverable() {
            return false;
        }
        let mut prefs = self.prefs.clone();
        prefs.pin = self.live.pinned;
        prefs.bilingual = self.live.meeting.config().view == View::Bilingual;
        prefs.font = self.live.meeting.config().font;
        prefs.opacity = self.live.meeting.config().opacity;
        let dir = std::mem::take(&mut self.dir);
        *self = Self::new(prefs);
        self.dir = dir;
        true
    }
    fn begin(&mut self) {
        self.epoch = Instant::now();
        self.elapsed = 0;
        self.setup = false;
        self.wake();
        self.workers = Some(Workers::new());
        self.listen();
    }
    fn listen(&mut self) {
        self.started = false;
        self.quiet = false;
        if let (Some(workers), Some(t)) = (
            &mut self.workers,
            self.selection.and_then(|i| self.targets.get(i)),
        ) {
            workers.listen(
                t.clone(),
                self.dir.join("models"),
                self.live.generation,
                self.epoch,
            )
        }
    }
    #[cfg(test)]
    pub(crate) fn advance(&mut self) {
        if let Some((en, vi)) = pipeline::replay(self.next) {
            let jobs = self.live.ingest(
                self.live.generation,
                Event::Commit(vec![Cue {
                    start: self.elapsed.saturating_sub(self.offset),
                    end: self.elapsed.saturating_sub(self.offset) + 3800,
                    text: en.into(),
                }]),
            );
            for job in jobs {
                self.live.result(&job, vi);
            }
            self.next += 1;
        } else {
            self.finish()
        }
    }
    pub(crate) fn finish(&mut self) {
        self.workers = None;
        self.live.stop();
        self.draining = None;
        self.wake()
    }
    fn wake(&mut self) {
        self.live.touch(self.elapsed);
        self.toolbar = true
    }
    fn info(&mut self, msg: impl Into<String>) {
        self.notice = msg.into();
        self.notice_until = self.elapsed + 3000;
        self.wake()
    }
    pub(crate) fn message(&mut self, m: Message) {
        match m {
            Message::Ready(g, at) if g == self.live.generation => {
                self.started = true;
                self.offset = at;
            }
            Message::Quiet(g, quiet) if g == self.live.generation => self.quiet = quiet,
            Message::Speech(g, mut event) if g == self.live.generation => {
                pipeline::clean(&self.prefs, &mut event);
                // TinyASR times restart at zero on each new capture. Live already accounts for the pause.
                let correction = self.offset.saturating_sub(self.live.origin());
                if let Event::Commit(cues) | Event::Replace(cues) = &mut event {
                    for c in cues {
                        c.start += correction;
                        c.end += correction
                    }
                }
                for job in self.live.ingest(g, event) {
                    if self.workers.as_ref().is_some_and(|w| w.submit(job)) {
                        self.pending += 1
                    } else {
                        self.problem = Some("Translation unavailable · English only")
                    }
                }
            }
            Message::Translation(job, answer) => {
                self.pending = self.pending.saturating_sub(1);
                if let Some(text) = answer {
                    if self.live.result(&job, &text) && !self.ended {
                        self.problem = None
                    }
                } else if !self.ended {
                    self.problem = Some("Install English and Vietnamese in macOS Translation")
                }
            }
            Message::Ended(g, err) if g == self.live.generation => {
                self.ended = true;
                if let Some(err) = err {
                    self.problem = Some(err)
                }
                self.draining.get_or_insert(self.elapsed);
            }
            _ => {}
        }
    }
    fn tick(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.elapsed = self.epoch.elapsed().as_millis() as u64;
        let mut dirty = false;
        for _ in 0..96 {
            let Some(m) = self.workers.as_ref().and_then(|r| r.rx.try_recv().ok()) else {
                break;
            };
            self.message(m);
            dirty = true;
        }
        if let Some(stop) = self.draining {
            let timeout = self.elapsed.saturating_sub(stop) > 8000;
            if self.ended && self.pending == 0 || timeout {
                if timeout {
                    self.problem =
                        Some("Timed out finishing · export contains finalized lines only")
                }
                self.finish();
                dirty = true
            }
        }
        if !self.notice.is_empty() && self.elapsed >= self.notice_until {
            self.notice.clear();
            dirty = true
        }
        let visible = self.live.toolbar(
            self.elapsed,
            self.menu != Menu::None
                || self.setup
                || self.draining.is_some()
                || !self.notice.is_empty()
                || self.quiet
                || !self.started
                || self.problem.is_some(),
        );
        if visible != self.toolbar {
            self.toolbar = visible;
            dirty = true
        }
        let height = self.height(w);
        if self.desired != height {
            self.desired = height;
            panel::set(w, self.live.pinned, height as f32);
            dirty = true
        }
        if dirty {
            cx.notify()
        }
    }
    fn export(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.live.meeting.segments().is_empty() {
            self.info("No finalized captions yet");
            return;
        }
        let format = [Format::Markdown, Format::Text, Format::Srt][i];
        let name = ["meeting.md", "meeting.txt", "meeting.srt"][i];
        let data = self.live.meeting.export(format);
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| self.dir.clone());
        let dialog = cx.prompt_for_new_path(&home, Some(name));
        cx.spawn(async move |this, cx| {
            let label = match dialog.await {
                Ok(Ok(Some(path))) => {
                    if cx
                        .background_executor()
                        .spawn(async move { prefs::export_new(&path, data.as_bytes()).is_ok() })
                        .await
                    {
                        "Saved"
                    } else {
                        "Choose a new writable filename"
                    }
                }
                Ok(Ok(None)) => return,
                _ => "Save dialog unavailable",
            };
            let _ = this.update(cx, |s, cx| {
                s.info(label);
                cx.notify()
            });
        })
        .detach()
    }
    pub(crate) fn act(&mut self, a: PanelAction, w: &mut Window, cx: &mut Context<Self>) {
        self.wake();
        let menu = self.menu;
        if menu == Menu::Review && matches!(a, More | AppearanceControls | Close) {
            self.live.back()
        }
        let toggle = |m| if menu == m { Menu::None } else { m };
        match a {
            Refresh => self.refresh(cx),
            ChooseApp => {
                if self.reset_empty() {
                    self.refresh(cx)
                }
            }
            Select(i) => self.selection = Some(i),
            Start if self.can_start() => self.begin(),
            Start => self.info("Select a meeting app"),
            Close if self.setup => w.remove_window(),
            Close => self.menu = toggle(Menu::Close),
            Discard => {
                self.workers = None;
                self.live.cancel();
                w.remove_window()
            }
            Mode(b) => {
                self.live
                    .meeting
                    .set_view(if b { View::Bilingual } else { View::Vietnamese })
            }
            Pause if self.draining.is_none() && !self.live.stopped => {
                if self.live.paused {
                    self.live.resume(self.elapsed);
                    self.offset = self.elapsed;
                    if self.workers.is_some() {
                        self.listen()
                    }
                } else {
                    self.live.pause();
                    if let Some(r) = &self.workers {
                        r.halt()
                    }
                }
            }
            Pause => {}
            Pin => {
                self.live.pinned ^= true;
                panel::set(w, self.live.pinned, 0.)
            }
            AppearanceControls => self.menu = toggle(Menu::AppearanceControls),
            More => self.menu = toggle(Menu::More),
            Mark(id) => {
                let _ = self.live.meeting.toggle_mark(id);
            }
            Copy(id) => {
                if let Ok(t) = self.live.meeting.copy_line(id) {
                    cx.write_to_clipboard(ClipboardItem::new_string(t));
                    self.info("Copied")
                }
            }
            Review => {
                self.menu = Menu::Review;
                self.live.review(0)
            }
            Older => {
                self.menu = Menu::Review;
                self.live.review(1)
            }
            Newer => {
                let i = self.live.current().unwrap_or_default() as usize;
                self.live.back();
                let n = self.live.meeting.segments().len();
                if i < n {
                    self.live.review(n - i - 1)
                } else {
                    self.menu = Menu::None
                }
            }
            Back => {
                self.live.back();
                self.menu = Menu::None
            }
            FontStep(n) | Opacity(n) => {
                let c = self.live.meeting.config();
                let (mut f, mut o) = (c.font, c.opacity);
                if matches!(a, FontStep(_)) {
                    f = f.saturating_add_signed(n)
                } else {
                    o = o.saturating_add_signed(n)
                }
                self.live.meeting.style(f, o)
            }
            Export(i) => self.export(i, cx),
            Stop => {
                self.menu = Menu::None;
                self.live.back();
                if let Some(r) = &self.workers {
                    self.ended = self.live.paused;
                    r.halt();
                    self.draining = Some(self.elapsed)
                } else {
                    self.finish()
                }
            }
        }
        cx.notify();
    }
}
#[cfg(test)]
mod tests {
    use super::{Caption, Cue, Event, Message, Prefs};
    #[test]
    fn late_translation_does_not_erase_capture_error() {
        let mut s = Caption::demo(Prefs::default());
        let jobs = s.live.ingest(
            0,
            Event::Commit(vec![Cue {
                start: 4000,
                end: 4100,
                text: "New".into(),
            }]),
        );
        s.message(Message::Ended(0, Some("Capture interrupted")));
        s.message(Message::Translation(jobs[0].clone(), Some("Mới".into())));
        assert_eq!(s.problem, Some("Capture interrupted"));
    }
    #[test]
    fn stale_frames_do_not_move_the_clock() {
        let mut s = Caption::new(Prefs::default());
        s.live.pause();
        s.live.resume(1000);
        s.message(Message::Ready(1, 1500));
        s.message(Message::Ready(0, 9999));
        assert_eq!(s.offset, 1500);
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::{Caption, Message, PathBuf, Prefs};
    #[test]
    fn empty_failed_session_offers_recovery_without_losing_preferences() {
        let mut s = Caption::new(Prefs::default());
        s.setup = false;
        s.dir = PathBuf::from("profile");
        s.message(Message::Ended(0, Some("Failed")));
        s.finish();
        assert!(s.recoverable());
        assert!(s.reset_empty());
        assert!(s.setup && !s.live.stopped && s.problem.is_none());
        assert_eq!(s.dir, PathBuf::from("profile"));
    }

    #[test]
    fn recovery_never_discards_live_or_finalized_lines() {
        let mut s = Caption::new(Prefs::default());
        s.setup = false;
        assert!(!s.reset_empty());
        let mut s = Caption::demo(Prefs::default());
        s.problem = Some("Interrupted");
        s.finish();
        assert!(!s.recoverable());
        assert!(!s.reset_empty());
        assert_eq!(s.live.current(), Some(1));
    }
}

#[cfg(test)]
mod source_tests {
    use super::{Caption, Prefs, Target};
    #[test]
    fn start_needs_a_selected_source_and_both_speech_assets() {
        let mut s = Caption::new(Prefs::default());
        s.targets.push(Target {
            pid: 92,
            name: "Safari".into(),
            bundle: "com.apple.Safari".into(),
        });
        s.selection = Some(0);
        assert!(!s.can_start());
        s.ready = true;
        assert!(s.can_start());
        s.loading = true;
        assert!(!s.can_start());
        s.loading = false;
        s.selection = None;
        assert!(!s.can_start());
    }
}

#[cfg(all(test, feature = "screenshots", target_os = "linux"))]
mod source_shots {
    use super::{Caption, Message, Prefs, Target, pipeline};
    use gpui::{AppContext, HeadlessAppContext, px, size};
    use std::sync::Arc;
    #[test]
    fn browser_selection_and_failure_layouts() {
        let mut cx = HeadlessAppContext::with_platform(
            gpui_platform::current_platform(true).text_system(),
            Arc::new(()),
            gpui_platform::current_headless_renderer,
        );
        for (name, height) in [("Browser", 346.), ("Permission", 108.)] {
            let win = cx
                .open_window(size(px(680.), px(height)), |_, cx| {
                    cx.new(|_| {
                        let mut s = Caption::new(Prefs::default());
                        s.targets = [
                            ("Google Chrome", "com.google.Chrome"),
                            ("Safari", "com.apple.Safari"),
                            ("Zoom", "us.zoom.xos"),
                            ("Calendar", "com.apple.iCal"),
                            ("Finder", "com.apple.finder"),
                        ]
                        .iter()
                        .enumerate()
                        .map(|(i, (name, bundle))| Target {
                            pid: i as i32 + 100,
                            name: name.to_string(),
                            bundle: bundle.to_string(),
                        })
                        .collect();
                        s.selection = Some(0);
                        s.ready = true;
                        if name == "Permission" {
                            s.setup = false;
                            s.message(Message::Ended(
                                0,
                                Some(pipeline::capture_issue(Some(8), false)),
                            ));
                            s.finish();
                        }
                        s
                    })
                })
                .unwrap();
            cx.simulate_window_scale_factor_change(win.into(), 2.);
            cx.run_until_parked();
            win.update(&mut cx, |s, w, _| {
                assert_eq!(s.height(w), height as u32);
                assert_eq!(s.can_start(), name == "Browser");
                assert_eq!(s.recoverable(), name == "Permission");
            })
            .unwrap();
            cx.update_window(win.into(), |_, w, app| {
                w.refresh();
                w.draw(app).clear(app);
            })
            .unwrap();
            cx.run_until_parked();
            let image = cx.capture_screenshot(win.into()).unwrap();
            assert_eq!(image.dimensions(), (1360, 2 * height as u32));
            if let Some(dir) = std::env::var_os("LOI_SHOTS") {
                image
                    .save(std::path::PathBuf::from(dir).join(format!("Loi-v033-{name}.png")))
                    .unwrap()
            }
        }
    }
}
