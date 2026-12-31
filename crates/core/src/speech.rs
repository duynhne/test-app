//! Backend-neutral streaming boundary, one session per source and language.
#[derive(Debug, PartialEq, Eq)]
pub enum Update {
    Partial(String),
    Final(String),
    Replace(String),
}
pub trait SpeechEngine {
    fn start(&self, language: &str) -> Result<Box<dyn SpeechSession + '_>, String>;
}
pub trait SpeechSession {
    /// 16 kHz mono, normalized finite samples.
    fn push(&mut self, frames: &[f32]) -> Result<Vec<Update>, String>;
    fn finish(self: Box<Self>) -> Vec<Update>;
    fn cancel(self: Box<Self>) {}
}
pub trait Translator {
    fn translate(&self, text: &str, from: &str, to: &str) -> Result<String, String>;
}
