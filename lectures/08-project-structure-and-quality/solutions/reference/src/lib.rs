//! 公開入口から集計する。
//!
//! ```
//! let summary = lecture08_reference::summarize_text("INFO|ok").unwrap();
//! assert_eq!(summary.info, 1);
//! ```
mod engine;
mod input;
mod model;
mod output;
mod parser;
pub use engine::Summary;
pub use model::{Level, Record};
pub use parser::ParseError;

use std::{fmt, io, path::Path};
#[derive(Debug)]
pub enum AppError {
    Io(io::Error),
    Parse(ParseError),
}
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io: {e}"),
            Self::Parse(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for AppError {}
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ParseError> for AppError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}

pub fn summarize_text(text: &str) -> Result<Summary, ParseError> {
    Ok(engine::summarize(&parser::parse_text(text)?))
}
pub fn run_path(path: &Path, out: &mut dyn io::Write) -> Result<(), AppError> {
    let text = input::read(path)?;
    let summary = summarize_text(&text)?;
    output::write_summary(out, &summary)?;
    Ok(())
}
