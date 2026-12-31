#![forbid(unsafe_code)]
use loi_core::speech::{SpeechEngine, SpeechSession, Update};
use tinyasr::{Event, Files, Models, Session, Word};

pub struct Engine(Models);
struct Stream<'a>(Session<'a>);
impl Engine {
    pub fn load(asr: &[u8], vad: &[u8]) -> Result<Self, String> {
        if asr.is_empty() || vad.is_empty() {
            return Err("empty model".into());
        }
        Models::load(Files { asr, vad })
            .map(Self)
            .map_err(String::from)
    }
}
impl SpeechEngine for Engine {
    fn start(&self, language: &str) -> Result<Box<dyn SpeechSession + '_>, String> {
        if !self.0.langs().contains(&language) {
            return Err("language unavailable".into());
        }
        Ok(Box::new(Stream(Session::new(
            &self.0,
            language,
            Default::default(),
        )?)))
    }
}
impl SpeechSession for Stream<'_> {
    fn push(&mut self, frames: &[f32]) -> Result<Vec<Update>, String> {
        if frames.iter().any(|s| !s.is_finite() || s.abs() > 1.) {
            return Err("invalid sample".into());
        }
        Ok(self
            .0
            .push(frames)
            .into_iter()
            .filter_map(convert)
            .collect())
    }
    fn finish(mut self: Box<Self>) -> Vec<Update> {
        self.0.finish().into_iter().filter_map(convert).collect()
    }
}
fn words(input: impl IntoIterator<Item = Word>) -> String {
    let mut s = String::new();
    for w in input {
        if !w.join && !s.is_empty() {
            s.push(' ')
        }
        s.push_str(&w.text)
    }
    s
}
pub fn convert(e: Event) -> Option<Update> {
    match e {
        Event::Commit(w) => Some(Update::Final(words(w))),
        Event::Replace(w) => Some(Update::Replace(words(w))),
        Event::Partial { open, tail } => Some(Update::Partial(words(open.into_iter().chain(tail)))),
        Event::Eou { .. } => None,
    }
}
pub fn decode(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if !bytes.len().is_multiple_of(2) {
        return Err("incomplete PCM sample".into());
    }
    Ok(bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.)
        .collect())
}

use loi_core::live::{Cue, Event as TimedEvent};
pub fn timed(event: Event) -> Option<TimedEvent> {
    let replace = matches!(event, Event::Replace(_));
    let input = match event {
        Event::Partial { open, tail } => {
            return Some(TimedEvent::Draft(words(open.into_iter().chain(tail))));
        }
        Event::Commit(w) | Event::Replace(w) => w,
        Event::Eou { .. } => return None,
    };
    let mut cues: Vec<Cue> = Vec::new();
    for word in input {
        if !word.start.is_finite()
            || !word.end.is_finite()
            || word.start < 0.
            || word.end < word.start
            || word.end > 864000.
        {
            return None;
        }
        if word.text.trim().is_empty() {
            continue;
        }
        let mut start = (word.start * 1000.).round() as u64;
        let end = (word.end * 1000.).round() as u64;
        if cues.last().is_none_or(|c| {
            c.text.ends_with(['.', '!', '?']) || start > c.end + 700 || c.text.len() >= 115
        }) {
            if let Some(prev) = cues.last() {
                start = start.max(prev.end)
            }
            cues.push(Cue {
                start,
                end: start + 1,
                text: String::new(),
            });
        }
        let c = cues.last_mut()?;
        c.end = c.end.max(end);
        if !word.join && !c.text.is_empty() {
            c.text.push(' ')
        }
        c.text.push_str(&word.text)
    }
    if replace {
        Some(TimedEvent::Replace(cues))
    } else if !cues.is_empty() {
        Some(TimedEvent::Commit(cues))
    } else {
        None
    }
}
pub struct TimedStream<'a>(Session<'a>);
impl Engine {
    pub fn english(&self) -> Result<TimedStream<'_>, String> {
        Session::new(&self.0, "en", Default::default()).map(TimedStream)
    }
}
impl TimedStream<'_> {
    pub fn push(&mut self, frames: &[f32]) -> Result<Vec<TimedEvent>, String> {
        if frames.iter().any(|v| !v.is_finite() || v.abs() > 1.) {
            return Err("invalid sample".into());
        }
        Ok(self.0.push(frames).into_iter().filter_map(timed).collect())
    }
    pub fn finish(mut self) -> Vec<TimedEvent> {
        self.0.finish().into_iter().filter_map(timed).collect()
    }
}
