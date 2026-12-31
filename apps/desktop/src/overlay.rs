//! GPUI meeting panel. All mutations run on the event thread.
use super::*;
use crate::pipeline::{self, Message, Target, Workers};
use loi_core::{
    Format, Source, View,
    live::{Cue, Event, Live},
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
    Demo,
    Close,
    Discard,
    Refresh,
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
    targets: Vec<Target>,
    selection: Option<usize>,
    loading: bool,
    setup: bool,
    demo: bool,
    workers: Option<Workers>,
    epoch: Instant,
    pub(crate) elapsed: u64,
    delay: u64,
    offset: u64,
    started: bool,
    draining: Option<u64>,
    ended: bool,
    pending: usize,
    next: u64,
    menu: Menu,
    toolbar: bool,
    desired: u32,
    notice: String,
    notice_until: u64,
    problem: Option<&'static str>,
    scroll_at: u64,
}
pub fn open(prefs: Prefs, dir: PathBuf, demo: bool, cx: &mut App) {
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
    let h = if demo { 118. } else { 346. };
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
        is_resizable: true,
        app_owns_titlebar_drag: true,
        window_min_size: Some(size(px(520.), px(52.))),
        ..Default::default()
    };
    cx.open_window(options, move |w, cx| {
        cx.new(move |cx| {
            let mut s = if demo {
                Caption::demo(prefs)
            } else {
                Caption::new(prefs)
            };
            s.dir = dir;
            if !demo {
                s.refresh(cx)
            }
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
    fn new(mut prefs: Prefs) -> Self {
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
            setup: true,
            demo: false,
            workers: None,
            epoch: Instant::now(),
            elapsed: 0,
            delay: 0,
            offset: 0,
            started: false,
            draining: None,
            ended: false,
            pending: 0,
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
    pub fn demo(p: Prefs) -> Self {
        let mut s = Self::new(p);
        s.begin(true);
        s
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        self.selection = None;
        self.targets.clear();
        cx.spawn(async move |this, cx| {
            let list = cx
                .background_executor()
                .spawn(async { pipeline::list() })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.targets = list;
                s.loading = false;
                cx.notify()
            });
        })
        .detach()
    }
    fn begin(&mut self, demo: bool) {
        self.epoch = Instant::now();
        self.elapsed = 0;
        self.demo = demo;
        self.setup = false;
        self.wake();
        if demo {
            self.started = true;
            self.advance()
        } else {
            self.workers = Some(Workers::new());
            self.listen();
        }
    }
    fn listen(&mut self) {
        self.started = false;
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
            self.delay = self.elapsed + 5500;
        } else {
            self.finish()
        }
    }
    fn finish(&mut self) {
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
    fn message(&mut self, m: Message) {
        match m {
            Message::Ready(g, at) if g == self.live.generation => {
                self.started = true;
                self.offset = at;
            }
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
        if self.demo && !self.live.paused && !self.live.stopped && self.elapsed >= self.delay {
            self.advance();
            dirty = true
        }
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
            Select(i) => self.selection = Some(i),
            Demo => self.begin(true),
            Start if self.selection.is_some() => self.begin(false),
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
                    if self.demo {
                        self.delay = self.elapsed + 2000
                    } else {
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
