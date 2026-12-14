//! テキストを `Record` の列にする。入出力は知らない。

// crate:: はこのクレートの根（lib.rs）から始まる絶対パス。
// lib.rs が model の型を pub use しているので、crate::Level と短く書ける。
use crate::{Level, Record};
use std::fmt;

/// 解析の失敗。行番号は1始まり。
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    /// 失敗した行の番号（1始まり）。
    pub line: usize,
    /// 失敗の理由。
    pub reason: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for ParseError {}

/// `LEVEL|message` の行を全部解析する。最初の不正な行で止める。
///
/// この関数は `pub` だが、`parser` モジュール自体が非公開なので、クレートの外からは見えない。
/// 外へ出す入口は lib.rs の `summarize_text` だけ。
pub fn parse_text(text: &str) -> Result<Vec<Record>, ParseError> {
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let fail = |reason| ParseError {
                line: i + 1,
                reason,
            };
            let (level, message) = line
                .split_once('|')
                .ok_or_else(|| fail("missing delimiter"))?;
            let level = match level {
                "INFO" => Level::Info,
                "WARN" => Level::Warn,
                "ERROR" => Level::Error,
                _ => return Err(fail("unknown level")),
            };
            if message.is_empty() {
                return Err(fail("empty message"));
            }
            Ok(Record::new(level, message.to_owned()))
        })
        .collect()
}

// 単体テスト：同じファイルに置き、cargo test のときだけコンパイルされる（#[cfg(test)]）。
// 子モジュールなので、親の非公開の項目にも触れられる。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_pipe_in_message() {
        let records = parse_text("WARN|a|b").unwrap();
        assert_eq!(records[0].message, "a|b");
    }

    #[test]
    fn reports_line_number() {
        let error = parse_text("INFO|ok\nINFO").unwrap_err();
        assert_eq!(
            error,
            ParseError {
                line: 2,
                reason: "missing delimiter"
            }
        );
    }
}
