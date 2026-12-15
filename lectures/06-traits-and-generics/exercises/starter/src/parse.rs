//! 本文を `Record` の列に変換する。不正な行の扱いは `Policy` で選ぶ。

use std::fs;
use std::path::Path;

use crate::error::{LoadError, ParseError, ParseErrorKind};
use crate::model::{Level, Record};

/// 不正な行に出会ったときの方針。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Policy {
    /// 最初の不正な行で止め、そのエラーを返す。
    #[default]
    Stop,
    /// 不正な行を `Parsed::rejected` に記録して、残りを読み続ける。
    Skip,
}

/// 読み込みの結果。受け付けた行と、記録した不正な行を持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    /// 受け付けた行。
    pub records: Vec<Record>,
    /// 読み飛ばした行の理由（`Policy::Skip` のときだけ増える）。
    pub rejected: Vec<ParseError>,
}

/// 一行を `Record` にする。`number` は1始まりの行番号で、エラーに残すためだけに使う。
pub fn parse_line(line: &str, number: usize) -> Result<Record, ParseError> {
    // 第4回の split_line は「なぜ None か」を捨てていた。ここでは理由を区別する。
    let error = |kind| ParseError { line: number, kind };
    let (level, message) = line
        .split_once('|')
        .ok_or_else(|| error(ParseErrorKind::MissingSeparator))?;
    let (level, message) = (level.trim(), message.trim());
    if level.is_empty() || message.is_empty() {
        return Err(error(ParseErrorKind::EmptyField));
    }
    let level = Level::from_label(level)
        .ok_or_else(|| error(ParseErrorKind::UnknownLevel(level.to_string())))?;
    Ok(Record {
        level,
        message: message.to_string(),
    })
}

/// 本文全体を読む。
///
/// `Policy::Stop` なら最初の不正な行の `ParseError` を返す。
/// `Policy::Skip` なら `Err` を返さず、不正な行を `rejected` に集める。
pub fn parse_text(text: &str, policy: Policy) -> Result<Parsed, ParseError> {
    let mut parsed = Parsed::default();
    // enumerate は0始まりなので、表示用に1を足す。空行も行番号に数える。
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match (parse_line(line, index + 1), policy) {
            (Ok(record), _) => parsed.records.push(record),
            (Err(error), Policy::Stop) => return Err(error),
            (Err(error), Policy::Skip) => parsed.rejected.push(error),
        }
    }
    Ok(parsed)
}

/// ファイルを読み、`parse_text` に渡す。
///
/// `map_err` で `io::Error` にファイル名を足し、`ParseError` は `?` が `From` で変換する。
pub fn load(path: &Path, policy: Policy) -> Result<Parsed, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(parse_text(&text, policy)?)
}
