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

// ---- 第5回：失敗を型で返す ------------------------------------------------

use std::{fmt, io, path::Path};

/// 一行の解析に失敗したことを表す。呼び出し元が「どの行で、なぜ」を判断できるように、
/// 行番号と理由を持つ。`reason` は `&'static str` なので、固定の文言だけを入れられる。
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub reason: &'static str,
}

/// 利用者向けの表示。`{}` や `to_string()` で使われる。
/// 開発者向けの表示（`{:?}`）は derive した `Debug` が受け持つ。
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

/// `Error` を実装すると、`Box<dyn Error>` に入れられ、ほかのエラーの原因（source）にもなれる。
/// `Debug + Display` が前提なので、両方を実装してから書く。
impl std::error::Error for ParseError {}

/// ファイルを読んで解析するときの失敗。発生した境界ごとに種類を分ける。
/// `PartialEq` がないのは、`io::Error` が比較できないため。
#[derive(Debug)]
pub enum LoadError {
    /// ファイルが開けない、読めない。
    Io(io::Error),
    /// 読めたが、中身の形式が正しくない。
    Parse(ParseError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "input: {e}"),
            // ParseError の表示をそのまま使う。
            Self::Parse(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for LoadError {
    /// 包んでいる元のエラーを返す。呼び出し元は source() をたどって原因の連鎖を表示できる。
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Parse(e) => Some(e),
        }
    }
}

/// `?` は `Err(e)` を返す前に `From::from(e)` を呼ぶ。
/// この実装があるので、`load_records` の中で `io::Error` に `?` を使える。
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

/// `LEVEL|message` の形の一行を `Record` にする。`number` はエラー表示用の行番号（1始まり）。
pub fn parse_line(line: &str, number: usize) -> Result<Record, ParseError> {
    // 理由だけを受け取って ParseError を作る小さなクロージャ。行番号は外から取り込む。
    let fail = |reason| ParseError {
        line: number,
        reason,
    };
    // split_once は Option を返す。ok_or_else で「None なら この Err」に変換し、? で返す。
    // ok_or_else はクロージャなので、成功したときは ParseError を作らない。
    let (level, message) = line
        .split_once('|')
        .ok_or_else(|| fail("missing delimiter"))?;
    let level = match level {
        "INFO" => Level::Info,
        "WARN" => Level::Warn,
        "ERROR" => Level::Error,
        // match の腕から関数ごと return できる。
        _ => return Err(fail("unknown level")),
    };
    if message.is_empty() {
        return Err(fail("empty message"));
    }
    // message は入力への借用（&str）。Record は String を所有するので、ここで複製する。
    Ok(Record::new(level, message.to_owned()))
}

/// 全行を解析する。方針は「最初の不正な行で止める」。
pub fn parse_text(text: &str) -> Result<Vec<Record>, ParseError> {
    // Iterator<Item = Result<Record, ParseError>> を Result<Vec<Record>, ParseError> に collect すると、
    // 最初の Err で反復を止めてその Err を返す。途中まで作った Vec は捨てられる。
    text.lines()
        .enumerate()
        .map(|(i, line)| parse_line(line, i + 1))
        .collect()
}

/// ファイルを読み、解析する。二種類の失敗を LoadError 一つにまとめて返す。
pub fn load_records(path: &Path) -> Result<Vec<Record>, LoadError> {
    // io::Error → LoadError::Io（From による変換）
    let text = std::fs::read_to_string(path)?;
    // ParseError → LoadError::Parse。? で取り出した Vec を Ok で包み直す。
    Ok(parse_text(&text)?)
}
