use crate::Error;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Remote,
    Mic,
}
#[derive(Clone, Copy)]
pub enum Format {
    Markdown,
    Text,
    Srt,
}
#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum View {
    #[default]
    Bilingual,
    Vietnamese,
}

pub struct Segment {
    pub id: u64,
    pub source: Source,
    pub start_ms: u64,
    pub end_ms: u64,
    pub original: String,
    pub vi: Option<String>,
    pub marked: bool,
    pub question: bool,
}
pub struct Config {
    pub history: bool,
    pub mic: bool,
    pub font: u8,
    pub opacity: u8,
    pub floating: bool,
    pub view: View,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            history: false,
            mic: false,
            font: 18,
            opacity: 95,
            floating: true,
            view: View::Bilingual,
        }
    }
}

#[derive(Default, PartialEq, Eq)]
enum State {
    #[default]
    Listening,
    Paused,
    Stopped,
}
/// One meeting per instance. Source timestamps must share the same monotonic origin.
#[derive(Default)]
pub struct Meeting {
    config: Config,
    state: State,
    records: Vec<Segment>,
    drafts: [String; 2],
    last: [Option<u64>; 2],
}
fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn time(t: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        t / 3_600_000,
        t / 60000 % 60,
        t / 1000 % 60,
        t % 1000
    )
}

impl Meeting {
    pub fn config(&self) -> &Config {
        &self.config
    }
    pub fn set_view(&mut self, v: View) {
        self.config.view = v;
    }
    pub fn style(&mut self, font: u8, opacity: u8) {
        self.config.font = font.clamp(12, 32);
        self.config.opacity = opacity.clamp(40, 100);
    }
    pub fn set_mic(&mut self, enabled: bool) {
        self.config.mic = enabled && self.state != State::Stopped;
        if !self.config.mic {
            self.drafts[Source::Mic as usize].clear();
        }
    }
    pub fn segments(&self) -> &[Segment] {
        &self.records
    }
    fn check(&self, s: Source) -> Result<(), Error> {
        if self.state != State::Listening {
            Err(Error::Inactive)
        } else if s == Source::Mic && !self.config.mic {
            Err(Error::Muted)
        } else {
            Ok(())
        }
    }
    pub fn commit(
        &mut self,
        source: Source,
        start_ms: u64,
        end_ms: u64,
        text: &str,
    ) -> Result<u64, Error> {
        self.check(source)?;
        let original = normalize(text);
        let ch = source as usize;
        if original.is_empty()
            || end_ms <= start_ms
            || self.last[ch].is_some_and(|last| start_ms < last)
        {
            return Err(Error::Invalid);
        }
        let id = self.records.len() as u64 + 1;
        let pos = self.records.partition_point(|s| s.start_ms <= start_ms);
        let question = original.ends_with(['?', '？']);
        self.records.insert(
            pos,
            Segment {
                id,
                source,
                start_ms,
                end_ms,
                original,
                question,
                marked: false,
                vi: None,
            },
        );
        self.last[ch] = Some(end_ms);
        self.drafts[ch].clear();
        Ok(id)
    }
    fn find_mut(&mut self, id: u64) -> Result<&mut Segment, Error> {
        self.records
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(Error::Missing)
    }
    pub fn translate(&mut self, id: u64, text: &str) -> Result<(), Error> {
        if self.state == State::Stopped {
            return Err(Error::Inactive);
        }
        let value = normalize(text);
        if value.is_empty() {
            return Err(Error::Invalid);
        }
        self.find_mut(id)?.vi = Some(value);
        Ok(())
    }
    pub fn draft(&self, s: Source) -> &str {
        &self.drafts[s as usize]
    }
    pub fn partial(&mut self, s: Source, text: &str) -> Result<(), Error> {
        self.check(s)?;
        self.drafts[s as usize] = normalize(text);
        Ok(())
    }
    pub fn pause(&mut self) -> Result<(), Error> {
        if self.state != State::Listening {
            return Err(Error::Inactive);
        }
        self.state = State::Paused;
        self.drafts = Default::default();
        Ok(())
    }
    pub fn resume(&mut self) -> Result<(), Error> {
        if self.state != State::Paused {
            return Err(Error::Inactive);
        }
        self.state = State::Listening;
        Ok(())
    }
    pub fn stop(&mut self) {
        self.state = State::Stopped;
        self.config.mic = false;
        self.drafts = Default::default();
    }
    pub fn toggle_mark(&mut self, id: u64) -> Result<bool, Error> {
        let record = self.find_mut(id)?;
        record.marked = !record.marked;
        Ok(record.marked)
    }
    fn content(&self, s: &Segment) -> String {
        match (self.config.view, &s.vi) {
            (View::Vietnamese, Some(t)) => t.clone(),
            (View::Vietnamese, None) => format!("[EN] {}", s.original),
            (View::Bilingual, Some(t)) => format!("{}\n{t}", s.original),
            (View::Bilingual, None) => s.original.clone(),
        }
    }
    pub fn copy_line(&self, id: u64) -> Result<String, Error> {
        self.records
            .iter()
            .find(|s| s.id == id)
            .map(|s| self.content(s))
            .ok_or(Error::Missing)
    }
    pub fn export(&self, f: Format) -> String {
        let mut out = String::new();
        if matches!(f, Format::Markdown) {
            out.push_str("# Meeting\n\n");
        }
        for (i, s) in self.records.iter().enumerate() {
            let who = match s.source {
                Source::Remote => "Meeting",
                Source::Mic => "You",
            };
            let start = time(s.start_ms);
            let content = self.content(s);
            let star = if s.marked { "★ " } else { "" };
            match f {
                Format::Srt => writeln!(
                    out,
                    "{}\n{} --> {}\n[{who}] {content}\n",
                    i + 1,
                    start,
                    time(s.end_ms)
                ),
                Format::Text => writeln!(out, "{start} [{who}] {star}{content}"),
                Format::Markdown => writeln!(
                    out,
                    "## {start} · {who} {star}\n\n    {}\n",
                    content.replace('\n', "\n    ")
                ),
            }
            .expect("String writes are infallible");
        }
        out
    }
}

impl Meeting {
    /// Used only by the single-app controller with no microphone input.
    pub(crate) fn rewind_remote(&mut self, count: usize) {
        self.records.truncate(count);
        self.drafts[0].clear();
        self.last[0] = self.records.last().map(|s| s.end_ms);
    }
}
