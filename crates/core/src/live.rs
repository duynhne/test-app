//! Single-app caption controller. Times are relative to one monotonic session.
use crate::Meeting;
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub start: u64,
    pub end: u64,
    pub text: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Draft(String),
    Commit(Vec<Cue>),
    Replace(Vec<Cue>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub session: u64,
    pub revision: u64,
    pub id: u64,
    pub text: String,
}
use crate::{Source, View};
pub struct Live {
    pub meeting: Meeting,
    pub paused: bool,
    pub stopped: bool,
    pub pinned: bool,
    pub generation: u64,
    session: u64,
    offset: u64,
    base: usize,
    revisions: Vec<u64>,
    revision: u64,
    anchor: Option<u64>,
    activity: u64,
}
impl Live {
    pub fn origin(&self) -> u64 {
        self.offset
    }
    pub fn new(session: u64) -> Self {
        Self {
            meeting: Meeting::default(),
            session,
            paused: false,
            stopped: false,
            pinned: true,
            generation: 0,
            offset: 0,
            base: 0,
            revisions: vec![],
            revision: 0,
            anchor: None,
            activity: 0,
        }
    }
    pub fn ingest(&mut self, generation: u64, event: Event) -> Vec<Job> {
        if self.stopped || self.paused || generation != self.generation {
            return vec![];
        }
        let replace = matches!(event, Event::Replace(_));
        let cues = match event {
            Event::Draft(t) => {
                let _ = self.meeting.partial(Source::Remote, &t);
                return vec![];
            }
            Event::Commit(c) | Event::Replace(c) => c,
        };
        let start = if replace {
            self.base
        } else {
            self.meeting.segments().len()
        };
        let mut last = self.meeting.segments()[..start]
            .last()
            .map_or(0, |s| s.end_ms);
        for c in &cues {
            if c.text.trim().is_empty()
                || c.end <= c.start
                || self.offset.checked_add(c.end).is_none()
                || c.start + self.offset < last
            {
                return vec![];
            }
            last = c.end + self.offset;
        }
        let mut marks = Vec::new();
        if replace {
            marks.extend(
                self.meeting.segments()[start..]
                    .iter()
                    .filter(|s| s.marked)
                    .map(|s| s.start_ms),
            );
            self.meeting.rewind_remote(start);
            self.revisions.truncate(start);
            self.revision += 1;
            if self.anchor.is_some_and(|id| id as usize > start) {
                self.back()
            }
        }
        let mut jobs = vec![];
        for c in cues {
            let at = self.offset + c.start;
            if let Ok(id) = self
                .meeting
                .commit(Source::Remote, at, self.offset + c.end, &c.text)
            {
                self.revisions.push(self.revision);
                if marks.contains(&at) {
                    let _ = self.meeting.toggle_mark(id);
                }
                jobs.push(Job {
                    session: self.session,
                    revision: self.revision,
                    id,
                    text: c.text,
                })
            }
        }
        jobs
    }
    pub fn result(&mut self, job: &Job, vi: &str) -> bool {
        job.session == self.session
            && job.id != 0
            && self.revisions.get((job.id - 1) as usize) == Some(&job.revision)
            && self.meeting.translate(job.id, vi).is_ok()
    }
    pub fn pause(&mut self) {
        if self.meeting.pause().is_ok() {
            self.paused = true;
            self.generation += 1
        }
    }
    pub fn resume(&mut self, at: u64) {
        if self.meeting.resume().is_ok() {
            self.offset = self
                .meeting
                .segments()
                .last()
                .map_or(at, |s| s.end_ms.max(at));
            self.base = self.meeting.segments().len();
            self.paused = false;
        }
    }
    pub fn stop(&mut self) {
        self.meeting.stop();
        self.stopped = true;
        self.paused = false
    }
    pub fn cancel(&mut self) {
        self.meeting = Meeting::default();
        self.revisions.clear();
        self.back();
        self.stop()
    }
    pub fn review(&mut self, before: usize) {
        if let Some(current) = self.current() {
            self.anchor = Some(current.saturating_sub(before as u64).max(1))
        }
    }
    pub fn back(&mut self) {
        self.anchor = None
    }
    pub fn reviewing(&self) -> bool {
        self.anchor.is_some()
    }
    pub fn current(&self) -> Option<u64> {
        self.anchor
            .or_else(|| self.meeting.segments().last().map(|s| s.id))
    }
    pub fn toolbar(&self, now: u64, busy: bool) -> bool {
        busy || self.stopped
            || self.paused
            || self.reviewing()
            || now.saturating_sub(self.activity) < 3000
    }
    pub fn touch(&mut self, now: u64) {
        self.activity = now
    }
    pub fn height(&self, toolbar: bool, lines: usize) -> u32 {
        let f = self.meeting.config().font as u32;
        let n = lines.clamp(1, 6) as u32;
        26 + if toolbar { 43 } else { 0 }
            + (f + 7) * n
            + if self.meeting.config().view == View::Bilingual {
                (f + 3) * n + 3
            } else {
                0
            }
    }
}
