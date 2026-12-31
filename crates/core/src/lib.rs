#![forbid(unsafe_code)]
mod meeting;
mod settings;
pub mod speech;
mod text;
pub use meeting::*;
pub use settings::*;
pub use text::*;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Muted,
    Inactive,
    Missing,
    Invalid,
}
pub mod live;
pub mod output;
