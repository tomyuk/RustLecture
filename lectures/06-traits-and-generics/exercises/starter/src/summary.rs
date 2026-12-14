//! レベル別の件数を集計する。

// 配布用の未実装版。実装が進むと不要になる警告を、この module に限って抑えている。
#![allow(unused)]

use std::fmt;

use crate::model::{Level, Record};
use crate::parse::Parsed;

/// レベル別の件数と、読み飛ばした行の数。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    /// INFO の件数。
    pub info: usize,
    /// WARN の件数。
    pub warn: usize,
    /// ERROR の件数。
    pub error: usize,
    /// 読み飛ばした行の数。
    pub rejected: usize,
}

impl Summary {
    /// 読み込み結果から集計する。`parsed` は借りるだけで、中身を移動しない。
    pub fn from_parsed(parsed: &Parsed) -> Self {
        todo!("第6回: from_parsed を実装する")
    }

    /// 記録の列からレベル別の件数を数える。読み飛ばした行は0件として扱う。
    pub fn from_records(records: &[Record]) -> Self {
        todo!("第6回: from_records を実装する")
    }

    /// 受け付けた行の合計。
    pub fn total(&self) -> usize {
        todo!("第6回: total を実装する")
    }
}

/// 人が読む一行の表示。`to_string()` や `{}` はこの実装を使う。
impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("第6回: fmt を実装する")
    }
}
