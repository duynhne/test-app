#![deny(unsafe_code)]
mod actions;
#[cfg(all(test, feature = "screenshots", target_os = "linux"))]
mod capture;
mod input;
mod navigation;
mod packs;
mod panel;
mod prefs;
#[cfg(test)]
mod tests;
mod views;

use actions::Act;
use gpui::{prelude::*, *};
use input::TextInput;
use loi_core::SETTINGS;
use navigation::Settings;
use prefs::Prefs;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SAMPLE: &str = "Deploy   carpenter on   e k s.";
const THEMES: [&str; 3] = ["System", "Light", "Dark"];
const TEMPLATES: [&str; 8] = [
    "General",
    "Code review",
    "Debug",
    "Architecture",
    "Refactor",
    "Research",
    "Documentation",
    "Incident",
];
struct Desktop {
    nav: Settings,
    p: Prefs,
    focus: FocusHandle,
    fields: [Entity<TextInput>; 5],
    dir: PathBuf,
    locked: bool,
    devices: Vec<String>,
    record: Option<usize>,
    dropdown: Option<usize>,
    drag: Option<bool>,
    notice: String,
    ready: [bool; 3],
    progress: Option<(usize, u8)>,
    checking: bool,
    licenses: bool,
    confirm: Option<Act>,
}
fn load(dir: &Path) -> (Prefs, bool) {
    match fs::read_to_string(dir.join("settings.json")) {
        Ok(s) => Prefs::parse(&s)
            .map(|p| (p, false))
            .unwrap_or_else(|_| (Prefs::default(), true)),
        Err(e) => (Prefs::default(), e.kind() != std::io::ErrorKind::NotFound),
    }
}
fn installed(dir: &Path) -> [bool; 3] {
    let packs = packs::catalog();
    std::array::from_fn(|i| {
        let p = &packs[i];
        let file = p.path(dir);
        file.metadata().is_ok_and(|m| m.len() < 64 << 20)
            && fs::read(file).is_ok_and(|data| p.valid(&data))
    })
}
impl Desktop {
    fn new(dir: PathBuf, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let (p, locked) = load(&dir);
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        let fields = [
            "Search vocabulary",
            "Spoken phrase",
            "Replace with",
            "Search history",
            "Try a phrase",
        ]
        .map(|label| {
            let field = cx.new(|cx| TextInput::new(label, cx));
            cx.observe(&field, |_, _, cx| cx.notify()).detach();
            field
        });
        fields[4].update(cx, |f, _| f.content = SAMPLE.into());
        Self {
            dir,
            locked,
            p,
            focus,
            fields,
            nav: Settings::default(),
            record: None,
            dropdown: None,
            devices: vec!["System Default".into()],
            drag: None,
            notice: String::new(),
            ready: [false; 3],
            progress: None,
            checking: false,
            licenses: false,
            confirm: None,
        }
    }
    fn scan(&mut self, cx: &mut Context<Self>) {
        let dir = self.dir.join("models");
        self.checking = true;
        cx.spawn(async move |this, cx| {
            let (ready, devices) = cx
                .background_executor()
                .spawn(async move {
                    #[cfg(target_os = "macos")]
                    let devices = std::process::Command::new("/usr/sbin/system_profiler")
                        .args(["SPAudioDataType", "-json"])
                        .output()
                        .map(|o| prefs::parse_inputs(&String::from_utf8_lossy(&o.stdout)))
                        .unwrap_or_default();
                    #[cfg(not(target_os = "macos"))]
                    let devices: Vec<String> = vec![];
                    (installed(&dir), devices)
                })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.devices.truncate(1);
                s.devices.extend(devices);
                s.ready = ready;
                s.checking = false;
                if s.p.active.is_some_and(|i| !ready[i] || !ready[2]) {
                    s.p.active = None;
                }
                cx.notify()
            });
        })
        .detach();
    }
    fn text(&self, i: usize, cx: &App) -> String {
        self.fields[i].read(cx).content.to_string()
    }
    fn title(&self) -> &'static str {
        self.nav.title()
    }
}
fn main() {
    // Check the installed helper and its wire format even without a display or Metal device.
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--check-bridge")
    {
        if !pipeline::check_bridge() {
            eprintln!("Bridge unavailable or incompatible");
            std::process::exit(1);
        }
        println!("Bridge OK");
        return;
    }
    gpui_platform::application().run(|cx: &mut App| {
        input::bind(cx);
        let dir = std::env::var_os("LOI_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let home = PathBuf::from(std::env::var_os("HOME").expect("Set HOME or LOI_HOME"));
                home.join(if cfg!(target_os = "macos") {
                    "Library/Application Support/Loi"
                } else {
                    ".local/share/loi"
                })
            });
        if std::env::args().any(|arg| arg == "--demo") {
            overlay::open(load(&dir).0, dir, true, cx);
            return;
        }
        let bounds = Bounds::centered(None, size(px(760.), px(520.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(740.), px(490.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Lời Settings".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                ..Default::default()
            },
            move |w, cx| {
                cx.new(move |cx| {
                    let mut s = Desktop::new(dir, w, cx);
                    s.scan(cx);
                    s
                })
            },
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        cx.activate(true);
    });
}
mod overlay;
#[cfg(all(test, feature = "screenshots"))]
mod overlay_test;
mod pipeline;
#[cfg(test)]
mod pipeline_tests;
