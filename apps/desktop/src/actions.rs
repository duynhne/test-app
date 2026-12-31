use super::*;
use std::time::{SystemTime, UNIX_EPOCH};
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    Meeting,
    Nav(usize),
    Menu(usize),
    Pick(usize, usize),
    Pin,
    Bilingual,
    Hold,
    Record(usize),
    Reset,
    Spaces,
    Replace,
    Save,
    Add,
    Remove(usize),
    Import,
    Export,
    Copy(usize),
    Delete(usize),
    Paste,
    Download(usize),
    Activate(usize),
    Uninstall(usize),
    Check,
    Licenses,
    CopyPrompt,
    Refresh,
    Dismiss,
}
use Act::*;
impl Desktop {
    pub fn persist(&mut self) {
        if self.locked {
            return;
        }
        let data = serde_json::to_vec_pretty(&self.p).unwrap();
        if fs::create_dir_all(&self.dir)
            .and_then(|_| prefs::atomic(&self.dir.join("settings.json"), &data))
            .is_err()
        {
            self.notice = "Unable to save settings. Changes are in memory only.".into();
        }
    }
    pub fn act(&mut self, a: Act, w: &mut Window, cx: &mut Context<Self>) {
        let old_menu = self.dropdown.take();
        let confirm = self.confirm.take();
        self.record = None;
        self.notice.clear();
        w.focus(&self.focus, cx);
        let result = (|| -> Result<bool, &'static str> {
            match a {
                Meeting => {
                    super::overlay::open(self.p.clone(), self.dir.clone(), false, cx);
                    return Ok(false);
                }
                Nav(i) => {
                    self.nav.select(i);
                    return Ok(false);
                }
                Menu(i) => {
                    if old_menu != Some(i) {
                        self.dropdown = Some(i)
                    }
                    return Ok(false);
                }
                Pick(0, j) => self.p.mic = self.devices[j].clone(),
                Pick(1, j) => self.p.theme = j,
                Pick(_, j) => self.p.template = j,
                Pin => self.p.pin ^= true,
                Bilingual => self.p.bilingual ^= true,
                Hold => self.p.hold ^= true,
                Record(i) => {
                    self.record = Some(i);
                    return Ok(false);
                }
                Reset => self.p.reset(),
                Spaces => self.p.spaces ^= true,
                Replace => self.p.replace ^= true,
                Save => self.p.save_text ^= true,
                Add => {
                    self.p.add(&self.text(1, cx), &self.text(2, cx))?;
                    for field in &self.fields[..3] {
                        field.update(cx, |f, cx| f.reset(w, cx))
                    }
                    self.notice = "Rule added".into();
                }
                Remove(_) | Delete(_) | Uninstall(_) if confirm != Some(a) => {
                    self.confirm = Some(a);
                    return Ok(false);
                }
                Remove(i) => {
                    self.p.words.remove(i);
                }
                Delete(i) => self.p.remove_entry(i),
                Paste => {
                    let text = cx
                        .read_from_clipboard()
                        .and_then(|v| v.text())
                        .ok_or("Clipboard has no text")?;
                    self.p.save(
                        &text,
                        &prefs::date(
                            SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs(),
                        ),
                    )?;
                }
                Copy(_) | CopyPrompt => {
                    let txt = if let Copy(i) = a {
                        self.p.entries[i].1.clone()
                    } else {
                        self.p.preview(&self.text(4, cx))
                    };
                    if txt.is_empty() {
                        return Err("Enter a phrase first");
                    }
                    cx.write_to_clipboard(ClipboardItem::new_string(txt));
                    self.notice = "Copied".into();
                    return Ok(false);
                }
                Activate(i) => {
                    if self.p.active == Some(i) {
                        self.p.active = None
                    } else {
                        self.p.activate(i, self.ready)?
                    }
                }
                Uninstall(i) => {
                    if !self.p.can_remove(i) {
                        return Err("Deactivate the language first");
                    }
                    fs::remove_file(packs::catalog()[i].path(&self.dir.join("models")))
                        .map_err(|_| "Removal failed")?;
                    self.ready[i] = false;
                    return Ok(false);
                }
                Download(i) => {
                    if self.progress.is_none() && !self.checking {
                        self.download(i, cx)
                    }
                    return Ok(false);
                }
                Check | Import | Export => {
                    self.file(a, cx);
                    return Ok(false);
                }
                Licenses => {
                    self.licenses ^= true;
                    return Ok(false);
                }
                Refresh => {
                    if self.progress.is_none() && !self.checking {
                        self.scan(cx)
                    }
                    return Ok(false);
                }
                Dismiss => return Ok(false),
            }
            Ok(true)
        })();
        match result {
            Ok(true) => self.persist(),
            Err(e) => self.notice = e.into(),
            _ => {}
        }
        cx.notify()
    }
    pub fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = &e.keystroke.key;
        if key == "escape" {
            self.act(Dismiss, w, cx);
            return;
        }
        if let Some(i) = self.record {
            let m = e.keystroke.modifiers;
            let mut keys = vec![];
            if m.control {
                keys.push("Ctrl")
            }
            if m.alt {
                keys.push("Option")
            }
            if m.shift {
                keys.push("Shift")
            }
            if m.platform {
                keys.push("Cmd")
            }
            let value = if key == "space" {
                "Space".into()
            } else {
                key.to_uppercase()
            };
            keys.push(&value);
            match self.p.assign(i, &keys.join(" + ")) {
                Ok(()) => {
                    self.notice.clear();
                    self.record = None;
                    self.persist()
                }
                Err(e) => self.notice = e.into(),
            }
            cx.stop_propagation();
            cx.notify()
        } else if key == "enter"
            && self.nav.index() == 4
            && self.fields[1..=2]
                .iter()
                .any(|f| f.focus_handle(cx).is_focused(w))
        {
            self.act(Add, w, cx)
        }
    }
    fn file(&self, a: Act, cx: &mut Context<Self>) {
        if a == Export {
            let data = self.p.export();
            let dialog = cx.prompt_for_new_path(&self.dir, Some("loi-vocabulary.json"));
            cx.spawn(async move |this, cx| {
                let msg = match dialog.await {
                    Ok(Ok(Some(path))) => {
                        if cx
                            .background_executor()
                            .spawn(async move { prefs::export_new(&path, data.as_bytes()).is_ok() })
                            .await
                        {
                            "Vocabulary exported"
                        } else {
                            "Export failed. Choose a new filename."
                        }
                    }
                    Ok(Ok(None)) => return,
                    _ => "File dialog unavailable",
                };
                let _ = this.update(cx, |s, cx| {
                    s.notice = msg.into();
                    cx.notify()
                });
            })
            .detach();
            return;
        }
        let dialog = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(
                if a == Check {
                    "Choose release.json"
                } else {
                    "Import vocabulary"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let data = match dialog.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => {
                    cx.background_executor()
                        .spawn(async move {
                            let p = &paths[0];
                            if p.metadata()
                                .is_ok_and(|m| m.is_file() && m.len() <= 2_000_000)
                            {
                                fs::read_to_string(p).ok()
                            } else {
                                None
                            }
                        })
                        .await
                }
                Ok(Ok(None)) => return,
                _ => None,
            };
            let _ = this.update(cx, |s, cx| {
                s.notice = match data {
                    Some(data) if a == Check => {
                        let v: serde_json::Value = serde_json::from_str(&data).unwrap_or_default();
                        let ver = v["version"].as_str().unwrap_or("");
                        match prefs::compare(VERSION, ver) {
                            Ok(true) => format!("Newer version available · {ver}"),
                            Ok(false) => "No newer version in this file".into(),
                            Err(_) => "Choose a valid release.json".into(),
                        }
                    }
                    Some(data) => match s.p.import(&data) {
                        Ok(()) => {
                            s.notice = "Vocabulary imported".into();
                            s.persist();
                            cx.notify();
                            return;
                        }
                        Err(e) => e.into(),
                    },
                    None => "Could not open file (2 MB limit)".into(),
                };
                cx.notify()
            });
        })
        .detach();
    }
    fn download(&mut self, i: usize, cx: &mut Context<Self>) {
        self.progress = Some((i, 0));
        let dir = self.dir.join("models");
        let (tx, rx) = std::sync::mpsc::channel();
        cx.spawn(async move |this, cx| {
            let task = cx.background_executor().spawn(async move {
                packs::catalog()[i].install(&dir, |n| {
                    let _ = tx.send(n);
                })
            });
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                match rx.try_recv() {
                    Ok(n) => {
                        let pct = rx.try_iter().last().unwrap_or(n);
                        let _ = this.update(cx, |s, cx| {
                            s.progress = Some((i, pct));
                            cx.notify()
                        });
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                    _ => {}
                }
            }
            let res = task.await;
            let _ = this.update(cx, |s, cx| {
                s.progress = None;
                match res {
                    Ok(()) => {
                        s.ready[i] = true;
                        s.notice = "Installed and verified".into()
                    }
                    Err(e) => s.notice = e,
                }
                cx.notify()
            });
        })
        .detach();
    }
}
