//! 第5回の題材：ログファイルを読み、行番号付きで失敗を返す。
//!
//! 失敗は二種類ある。ファイルが読めない（`io::Error`）と、中身の形式が違う（`ParseError`）。
//! 呼び出し元が区別できるように、`LoadError` の別々の値として返す。

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warn,
    Error,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: Level,
    pub message: String,
}
impl Record {
    pub fn new(level: Level, message: String) -> Self {
        Self { level, message }
    }
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

use std::{fmt, io, path::Path};
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub reason: &'static str,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}
impl std::error::Error for ParseError {}
#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Parse(ParseError),
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "input: {e}"),
            Self::Parse(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Parse(e) => Some(e),
        }
    }
}
impl From<io::Error> for LoadError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ParseError> for LoadError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}
#[allow(unused_variables)]
pub fn parse_line(line: &str, number: usize) -> Result<Record, ParseError> {
    todo!("第5回: parse_lineを実装してください")
}
#[allow(unused_variables)]
pub fn parse_text(text: &str) -> Result<Vec<Record>, ParseError> {
    todo!("第5回: parse_textを実装してください")
}
#[allow(unused_variables)]
pub fn load_records(path: &Path) -> Result<Vec<Record>, LoadError> {
    todo!("第5回: load_recordsを実装してください")
}
