//! レベル別の件数を集計する。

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
        // 構造体更新記法：rejected 以外のフィールドは from_records の結果から取る。
        Self {
            rejected: parsed.rejected.len(),
            ..Self::from_records(&parsed.records)
        }
    }

    /// 記録の列からレベル別の件数を数える。読み飛ばした行は0件として扱う。
    pub fn from_records(records: &[Record]) -> Self {
        let mut summary = Self::default();
        for record in records {
            // match に全列挙子を書いておくと、Level に列挙子を足したときにここでコンパイルエラーになる。
            match record.level {
                Level::Info => summary.info += 1,
                Level::Warn => summary.warn += 1,
                Level::Error => summary.error += 1,
            }
        }
        summary
    }

    /// 受け付けた行の合計。
    pub fn total(&self) -> usize {
        self.info + self.warn + self.error
    }
}

/// 人が読む一行の表示。`to_string()` や `{}` はこの実装を使う。
impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "INFO={} WARN={} ERROR={} rejected={}",
            self.info, self.warn, self.error, self.rejected
        )
    }
}
