use std::fs;
use std::io::Write;
use std::path::Path;
type Checked<T> = Result<T, &'static str>;
const BAD: &str = "Invalid settings file";
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Prefs {
    pub font: u8,
    pub opacity: u8,
    pub pin: bool,
    pub theme: usize,
    pub save_text: bool,
    pub keys: [String; 3],
    pub words: Vec<(String, String)>,
    pub entries: Vec<(String, String)>,
    pub replace: bool,
    pub spaces: bool,
    pub template: usize,
    pub active: Option<usize>,
    pub mic: String,
    pub bilingual: bool,
    pub hold: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            font: 18,
            opacity: 95,
            pin: true,
            theme: 0,
            save_text: false,
            keys: ["Option + Space", "Option + T", "Option + M"].map(Into::into),
            words: [
                ("kube control", "kubectl"),
                ("e k s", "EKS"),
                ("flux cd", "FluxCD"),
                ("carpenter", "Karpenter"),
                ("terra form", "Terraform"),
            ]
            .map(|(a, b)| (a.into(), b.into()))
            .to_vec(),
            entries: vec![],
            replace: true,
            spaces: true,
            template: 0,
            active: None,
            mic: "System Default".into(),
            bilingual: true,
            hold: true,
        }
    }
}
fn matches(items: &[(String, String)], q: &str) -> Vec<usize> {
    let q = q.trim().to_lowercase();
    items
        .iter()
        .enumerate()
        .filter(|(_, (a, b))| a.to_lowercase().contains(&q) || b.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}
impl Prefs {
    pub fn slide(&mut self, font: bool, x: f32) {
        let x = x.clamp(0., 1.);
        if font {
            self.font = 12 + (x * 20.).round() as u8
        } else {
            self.opacity = 40 + (x * 60.).round() as u8
        }
    }
    pub fn assign(&mut self, i: usize, k: &str) -> Checked<()> {
        let mut parts = k.split(" + ").collect::<Vec<_>>();
        let key = parts.pop().ok_or(BAD)?;
        let mods = ["Ctrl", "Option", "Shift", "Cmd"]
            .into_iter()
            .filter(|m| parts.contains(m))
            .collect::<Vec<_>>();
        if i >= 3
            || mods != parts
            || !mods.iter().any(|m| *m != "Shift")
            || !(key == "Space"
                || key.len() == 1
                    && key
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()))
        {
            return Err("Use a modifier with a letter, number or Space");
        }
        if matches!(
            k,
            "Cmd + Q" | "Cmd + W" | "Cmd + V" | "Cmd + C" | "Cmd + X" | "Cmd + A" | "Cmd + Space"
        ) || self.keys.iter().enumerate().any(|(j, v)| i != j && k == v)
        {
            return Err("Reserved or already assigned");
        }
        self.keys[i] = k.into();
        Ok(())
    }
    pub fn reset(&mut self) {
        self.keys = Self::default().keys;
    }
    pub fn add(&mut self, a: &str, b: &str) -> Checked<()> {
        if [a, b]
            .iter()
            .any(|s| s.trim().is_empty() || s.len() > 128 || s.chars().any(char::is_control))
        {
            return Err("Enter two short single-line phrases");
        }
        if self.words.len() >= 1000 {
            return Err("Limit of 1,000 rules reached");
        }
        if self.words.iter().any(|(x, _)| x == a.trim()) {
            return Err("Phrase already exists");
        }
        self.words.push((a.trim().into(), b.trim().into()));
        Ok(())
    }
    pub fn export(&self) -> String {
        serde_json::to_string_pretty(&self.words).unwrap()
    }
    pub fn import(&mut self, data: &str) -> Checked<()> {
        let rows: Vec<(String, String)> =
            serde_json::from_str(data).map_err(|_| "Expected JSON pairs")?;
        let mut tmp = self.clone();
        for row in rows {
            if !tmp.words.contains(&row) {
                tmp.add(&row.0, &row.1)?
            }
        }
        self.words = tmp.words;
        Ok(())
    }
    pub fn match_words(&self, q: &str) -> Vec<usize> {
        matches(&self.words, q)
    }
    pub fn match_history(&self, q: &str) -> Vec<usize> {
        matches(&self.entries, q)
    }
    pub fn save(&mut self, text: &str, day: &str) -> Checked<()> {
        if !self.save_text {
            return Err("Enable text history first");
        }
        if text.trim().is_empty() || text.len() > 4096 || self.entries.len() >= 500 {
            return Err("Use 1–4096 bytes, up to 500 entries");
        }
        self.entries.insert(0, (day.into(), text.trim().into()));
        Ok(())
    }
    pub fn remove_entry(&mut self, i: usize) {
        if i < self.entries.len() {
            self.entries.remove(i);
        }
    }
    pub fn parse(data: &str) -> Checked<Self> {
        let mut p: Self = serde_json::from_str(data).map_err(|_| BAD)?;
        if !(12..=32).contains(&p.font)
            || !(40..=100).contains(&p.opacity)
            || p.theme > 2
            || p.template >= loi_core::TEMPLATES.len()
            || p.active.is_some_and(|i| i > 1)
            || p.entries.len() > 500
            || p.entries
                .iter()
                .any(|(d, s)| d.len() != 10 || s.len() > 4096)
            || p.mic.len() > 512
        {
            return Err(BAD);
        }
        for (i, k) in p.keys.clone().iter().enumerate() {
            p.assign(i, k)?
        }
        for (a, b) in std::mem::take(&mut p.words) {
            p.add(&a, &b)?
        }
        Ok(p)
    }
    pub fn clean(&self, s: &str) -> String {
        let rules = self
            .words
            .iter()
            .filter(|_| self.replace)
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect::<Vec<_>>();
        if self.spaces {
            loi_core::clean(s, &rules)
        } else {
            loi_core::replace_phrases(s, &rules)
        }
    }
    pub fn preview(&self, s: &str) -> String {
        loi_core::prompt(loi_core::TEMPLATES[self.template].0, &self.clean(s), "")
            .unwrap_or_default()
    }
    pub fn activate(&mut self, i: usize, r: [bool; 3]) -> Checked<()> {
        if i >= 2 || !r[i] || !r[2] {
            return Err("Install speech detection and a language first");
        }
        self.active = Some(i);
        Ok(())
    }
    pub fn can_remove(&self, i: usize) -> bool {
        i < 3 && self.active != Some(i) && (i != 2 || self.active.is_none())
    }
}
pub fn compare(current: &str, next: &str) -> Checked<bool> {
    let parse = |s: &str| semver::Version::parse(s).map_err(|_| "Invalid version");
    Ok(parse(next)?.cmp_precedence(&parse(current)?).is_gt())
}
// Civil date from whole UTC days, using March-based 400-year cycles.
pub fn date(epoch: u64) -> String {
    let z = epoch / 86400 + 719468;
    let era = z / 146097;
    let d = z % 146097;
    let y = (d - d / 1460 + d / 36524 - d / 146096) / 365;
    let day = d - (365 * y + y / 4 - y / 100);
    let mp = (5 * day + 2) / 153;
    let dd = day - (153 * mp + 2) / 5 + 1;
    let m = (mp + 2) % 12 + 1;
    format!("{:04}-{m:02}-{dd:02}", y + era * 400 + u64::from(m <= 2))
}
#[cfg(any(test, target_os = "macos"))]
pub fn parse_inputs(raw: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(raw).unwrap_or_default();
    v["SPAudioDataType"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x["_items"].as_array())
        .flatten()
        .filter(|x| {
            let channels = &x["coreaudio_device_input"];
            channels
                .as_u64()
                .or_else(|| channels.as_str()?.parse().ok())
                .unwrap_or(0)
                > 0
        })
        .filter_map(|x| x["_name"].as_str().map(str::to_string))
        .collect()
}
pub fn atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut opts = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.write(true).create_new(true).open(&tmp)?;
    let res = f
        .write_all(bytes)
        .and_then(|_| f.sync_all())
        .and_then(|_| fs::rename(&tmp, path));
    if res.is_err() {
        let _ = fs::remove_file(tmp);
    }
    res
}
pub fn export_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut opts = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.write(true).create_new(true).open(path)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}
