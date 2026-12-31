//! Workers own all model state. Only structured events cross the UI boundary.
use super::{Prefs, packs};
use loi_core::live::{Event, Job};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::Instant,
};
#[derive(Clone, serde::Deserialize, Debug)]
pub struct Target {
    pub pid: i32,
    pub name: String,
    pub bundle: String,
}
pub fn targets(input: &[u8]) -> Vec<Target> {
    let mut apps = serde_json::from_slice::<Vec<Target>>(input).unwrap_or_default();
    apps.retain(|a| {
        a.pid > 0
            && !a.name.trim().is_empty()
            && !a.bundle.is_empty()
            && a.pid as u32 != std::process::id()
    });
    let priority = |t: &Target| {
        !matches!(
            t.bundle.as_str(),
            "com.google.Chrome"
                | "com.apple.Safari"
                | "com.microsoft.edgemac"
                | "org.mozilla.firefox"
                | "com.brave.Browser"
                | "us.zoom.xos"
                | "com.microsoft.teams2"
        )
    };
    apps.sort_by(|a, b| {
        priority(a)
            .cmp(&priority(b))
            .then_with(|| a.name.cmp(&b.name))
    });
    apps
}
#[cfg(test)]
fn helper() -> Option<Command> {
    let mut c = Command::new("python3");
    c.arg(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/bridge.py"
    ));
    Some(c)
}
#[cfg(not(test))]
fn helper() -> Option<Command> {
    let file = std::env::current_exe().ok()?.parent()?.join("loi-bridge");
    Some(Command::new(file))
}
fn list_output() -> Option<std::process::Output> {
    helper()?.arg("list").output().ok()
}

// An empty JSON array is valid on a runner. No output or a malformed reply is not.
pub(super) fn valid_list(success: bool, bytes: &[u8]) -> bool {
    success && serde_json::from_slice::<Vec<Target>>(bytes).is_ok()
}

pub fn check_bridge() -> bool {
    list_output().is_some_and(|out| valid_list(out.status.success(), &out.stdout))
        && helper()
            .and_then(|mut c| c.arg("picker-protocol").output().ok())
            .is_some_and(|out| picker_compatible(out.status.success(), &out.stdout))
}

pub fn list() -> Vec<Target> {
    list_output()
        .filter(|v| v.status.success())
        .map(|v| targets(&v.stdout))
        .unwrap_or_default()
}
pub fn samples(bytes: &[u8]) -> Option<Vec<f32>> {
    if bytes.len() != 1280 {
        return None;
    }
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| {
            let v = f32::from_le_bytes(*b);
            v.is_finite().then(|| v.clamp(-1., 1.))
        })
        .collect()
}
pub fn clean(p: &Prefs, e: &mut Event) {
    match e {
        Event::Draft(t) => *t = p.clean(t),
        Event::Commit(v) | Event::Replace(v) => {
            for cue in v {
                cue.text = p.clean(&cue.text)
            }
        }
    }
}
pub fn decode_vi(line: &str) -> Option<String> {
    serde_json::from_str::<String>(line)
        .ok()
        .filter(|s| !s.trim().is_empty())
}
#[cfg(test)]
pub fn replay(index: u64) -> Option<(&'static str, &'static str)> {
    [
        (
            "Can we move the rollout to Friday?",
            "Dời lịch triển khai sang thứ Sáu được không?",
        ),
        (
            "Let's test the new version in staging first.",
            "Hãy thử phiên bản mới trên staging trước.",
        ),
        (
            "Who will check the error rate?",
            "Ai sẽ kiểm tra tỷ lệ lỗi?",
        ),
        (
            "I'll review the dashboard after lunch.",
            "Tôi sẽ xem lại bảng theo dõi sau bữa trưa.",
        ),
    ]
    .get(index as usize)
    .copied()
}
#[derive(Default)]
pub struct Gate(Mutex<(bool, Option<Child>)>);
impl Gate {
    fn attach(&self, mut child: Child) -> bool {
        let mut state = self.0.lock().unwrap();
        if state.0 {
            drop(state);
            let _ = child.kill();
            let _ = child.wait();
            return false;
        }
        state.1 = Some(child);
        true
    }
    // Only the worker waits after pipe EOF. Release the gate between polls so
    // Pause/Stop can still kill the child if the process has not exited yet.
    fn exit_code(&self) -> Option<i32> {
        for _ in 0..100 {
            {
                let mut state = self.0.lock().unwrap();
                if state.0 {
                    return None;
                }
                if let Some(status) = state.1.as_mut()?.try_wait().ok()? {
                    state.1.take();
                    return status.code();
                }
            }
            thread::sleep(std::time::Duration::from_millis(10));
        }
        None
    }
    pub fn close(&self) {
        let mut state = self.0.lock().unwrap();
        state.0 = true;
        if let Some(mut child) = state.1.take() {
            let _ = child.kill();
            thread::spawn(move || {
                let _ = child.wait();
            });
        }
    }
    pub fn closed(&self) -> bool {
        self.0.lock().unwrap().0
    }
}
pub enum Message {
    Ready(u64, u64),
    Quiet(u64, bool),
    Speech(u64, Event),
    Translation(Job, Option<String>),
    Ended(u64, Option<&'static str>),
}
pub struct Workers {
    pub rx: Receiver<Message>,
    tx: SyncSender<Message>,
    audio: Arc<Gate>,
    translator: Arc<Gate>,
    jobs: SyncSender<Job>,
}
impl Workers {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel(64);
        let (jobs, work) = mpsc::sync_channel(16);
        let translator = Arc::new(Gate::default());
        let owner = translator.clone();
        let out = tx.clone();
        thread::spawn(move || {
            translate(owner.clone(), work, out);
            owner.close()
        });
        Self {
            rx,
            tx,
            audio: Arc::default(),
            translator,
            jobs,
        }
    }
    pub fn submit(&self, job: Job) -> bool {
        self.jobs.try_send(job).is_ok()
    }
    pub fn halt(&self) {
        self.audio.close()
    }
    pub fn listen(&mut self, target: Target, dir: PathBuf, generation: u64, epoch: Instant) {
        self.halt();
        self.audio = Arc::default();
        let gate = self.audio.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = capture(&gate, &tx, target, dir, generation, epoch);
            gate.close();
            let _ = tx.send(Message::Ended(generation, result.err()));
        });
    }
}
impl Drop for Workers {
    fn drop(&mut self) {
        self.halt();
        self.translator.close()
    }
}
fn capture(
    gate: &Gate,
    tx: &SyncSender<Message>,
    target: Target,
    dir: PathBuf,
    generation: u64,
    epoch: Instant,
) -> Result<(), &'static str> {
    let catalog = packs::catalog();
    let load = |i: usize| {
        let p = &catalog[i];
        let file = p.path(&dir);
        if file.metadata().map_or(true, |m| m.len() > 64 << 20) {
            return Err("Install English and Silero VAD in Speech Models.");
        }
        let b = std::fs::read(file).map_err(|_| "Cannot read model")?;
        if !p.valid(&b) {
            return Err("Model checksum failed. Reinstall in Speech Models.");
        }
        Ok(b)
    };
    let model =
        loi_tinyasr::Engine::load(&load(0)?, &load(2)?).map_err(|_| "Unable to load TinyASR")?;
    let mut stream = model.english().map_err(|_| "English is unavailable")?;
    if gate.closed() {
        return Ok(());
    }
    let mut child = helper()
        .ok_or("Bridge unavailable")?
        .arg("pick-audio")
        .arg(target.pid.to_string())
        .arg(target.bundle)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Run make bridge on macOS 26")?;
    let mut pipe = child.stdout.take().unwrap();
    if !gate.attach(child) {
        return Ok(());
    }
    let mut packet = [0; 1280];
    let mut started = false;
    let mut signal = Signal::default();
    let emit = |updates: Vec<Event>| -> Result<(), &'static str> {
        for e in updates {
            tx.send(Message::Speech(generation, e))
                .map_err(|_| "Closed")?
        }
        Ok(())
    };
    while !gate.closed() && pipe.read_exact(&mut packet).is_ok() {
        if gate.closed() {
            break;
        }
        if !started {
            started = true;
            tx.send(Message::Ready(
                generation,
                epoch.elapsed().as_millis() as u64,
            ))
            .map_err(|_| "Closed")?;
        }
        let pcm = samples(&packet).ok_or("Invalid audio buffer")?;
        let before = signal.quiet();
        signal.observe(&pcm);
        if before != signal.quiet() {
            tx.send(Message::Quiet(generation, signal.quiet()))
                .map_err(|_| "Closed")?;
        }
        emit(stream.push(&pcm).map_err(|_| "Speech recognition failed")?)?;
    }
    if started {
        emit(stream.finish())?
    }
    let code = gate.exit_code();
    if gate.closed() {
        Ok(())
    } else {
        Err(capture_issue(code, started))
    }
}
fn translate(gate: Arc<Gate>, work: Receiver<Job>, tx: SyncSender<Message>) {
    let Some(mut cmd) = helper() else { return };
    let Ok(mut child) = cmd
        .arg("translate")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    if !gate.attach(child) {
        return;
    }
    for job in work {
        if gate.closed() {
            break;
        }
        let mut line = String::new();
        let ok = writeln!(input, "{}", serde_json::to_string(&job.text).unwrap()).is_ok()
            && input.flush().is_ok()
            && output.read_line(&mut line).is_ok_and(|n| n > 0);
        if tx
            .send(Message::Translation(job, decode_vi(&line)))
            .is_err()
            || !ok
        {
            break;
        }
    }
}

// Stable exit codes only. Never copy stderr or the application's name into diagnostics.
pub(super) fn capture_issue(code: Option<i32>, started: bool) -> &'static str {
    match code {
        Some(2) => "Invalid audio source. Choose the app again.",
        Some(3) => "ScreenCaptureKit could not start. Check the app and macOS settings.",
        Some(4) => "Audio stream stopped. Reopen the meeting app and try again.",
        Some(5) => "Audio format conversion failed. Check the audio device.",
        Some(6) => "Audio processing overloaded. Reduce system load and try again.",
        Some(7) => "Audio connection closed. Restart Lời.",
        Some(8) => {
            "macOS declined sharing. Check Screen & System Audio Recording or device policy."
        }
        Some(10) => PICKER_CANCELLED,
        Some(11) => "Select the same app in Lời and the macOS picker. No audio was captured.",
        Some(12) => "Could not open the macOS picker. Close other sharing sessions and retry.",
        Some(13) => "Audio timed out. Play a video in the selected app and retry.",
        Some(9) => "App or display unavailable. Choose an open meeting app.",
        _ if started => "Capture interrupted. Check the meeting app.",
        _ => "No audio received. Check the source and try again.",
    }
}

#[derive(Default)]
pub(super) struct Signal(u16);
impl Signal {
    // 320 samples at 16 kHz per packet. Never store the samples.
    pub(super) fn observe(&mut self, pcm: &[f32]) {
        self.0 = if pcm.iter().any(|v| v.abs() > 0.0001) {
            0
        } else {
            self.0.saturating_add(1)
        };
    }
    pub(super) fn quiet(&self) -> bool {
        self.0 >= 250
    }
}

pub const PICKER_CANCELLED: &str = "Sharing cancelled. Select an app when you’re ready.";
pub(super) fn picker_compatible(success: bool, bytes: &[u8]) -> bool {
    success && bytes == b"single-app-v1\n"
}
