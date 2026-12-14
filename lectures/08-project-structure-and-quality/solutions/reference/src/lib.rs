//! ログの集計ライブラリ。公開入口から集計する。
//!
//! クレートの外に見せるのは、この lib.rs で `pub` にした名前だけ。
//! 内部のモジュール（parser、engine、input、output）の構成は、利用者に影響せずに変えられる。
//!
//! ```
//! let summary = lecture08_reference::summarize_text("INFO|ok").unwrap();
//! assert_eq!(summary.info, 1);
//! ```

// mod 宣言：同じディレクトリの engine.rs などをモジュールとして読み込む。pub がないので非公開。
mod engine;
mod input;
mod model;
mod output;
mod parser;

// pub use：内部のモジュールにある型を、クレートの根から公開し直す（再公開）。
// 利用者は lecture08_reference::Summary と書け、engine という内部の名前を知らなくてよい。
pub use engine::Summary;
pub use model::{Level, Record};
pub use parser::ParseError;

use std::{fmt, io, path::Path};

/// `run_path` の失敗。入出力の失敗と解析の失敗を区別する。
#[derive(Debug)]
pub enum AppError {
    /// ファイルの読み込み、または結果の書き込みに失敗した。
    Io(io::Error),
    /// 入力の形式が正しくない。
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

/// テキストを解析して集計する。入出力を含まないので、テストしやすい。
///
/// ```
/// use lecture08_reference::summarize_text;
///
/// let summary = summarize_text("INFO|起動\nERROR|失敗").unwrap();
/// assert_eq!((summary.info, summary.error), (1, 1));
/// assert!(summarize_text("BAD|x").is_err());
/// ```
pub fn summarize_text(text: &str) -> Result<Summary, ParseError> {
    Ok(engine::summarize(&parser::parse_text(text)?))
}

/// ファイルを読み、集計し、結果を `out` へ書く。CLI の本体。
///
/// 出力先を `&mut dyn Write` で受け取るので、テストでは `Vec<u8>` を渡せる。
pub fn run_path(path: &Path, out: &mut dyn io::Write) -> Result<(), AppError> {
    let text = input::read(path)?; // io::Error → AppError::Io
    let summary = summarize_text(&text)?; // ParseError → AppError::Parse
    output::write_summary(out, &summary)?;
    Ok(())
}
