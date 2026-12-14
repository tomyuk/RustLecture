//! 本文を `Record` の列に変換する。不正な行の扱いは `Policy` で選ぶ。

// 配布用の未実装版。実装が進むと不要になる警告を、この module に限って抑えている。
#![allow(unused)]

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
    todo!("第5回: parse_line を実装する")
}

/// 本文全体を読む。
///
/// `Policy::Stop` なら最初の不正な行の `ParseError` を返す。
/// `Policy::Skip` なら `Err` を返さず、不正な行を `rejected` に集める。
pub fn parse_text(text: &str, policy: Policy) -> Result<Parsed, ParseError> {
    todo!("第5回: parse_text を実装する")
}

/// ファイルを読み、`parse_text` に渡す。
///
/// `map_err` で `io::Error` にファイル名を足し、`ParseError` は `?` が `From` で変換する。
pub fn load(path: &Path, policy: Policy) -> Result<Parsed, LoadError> {
    todo!("第5回: load を実装する")
}
