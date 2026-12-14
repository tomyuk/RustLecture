//! 集計。`Record` の列を受け取り、件数をまとめる。入出力も解析も知らない。

use crate::{Level, Record};

/// 重要度ごとの件数。
#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    /// `Info` の件数。
    pub info: usize,
    /// `Warn` の件数。
    pub warn: usize,
    /// `Error` の件数。
    pub error: usize,
}

/// 件数を数える。`pub(crate)`：クレートの中からは呼べるが、外の利用者には見えない。
pub(crate) fn summarize(records: &[Record]) -> Summary {
    let mut s = Summary {
        info: 0,
        warn: 0,
        error: 0,
    };
    for r in records {
        match r.level {
            Level::Info => s.info += 1,
            Level::Warn => s.warn += 1,
            Level::Error => s.error += 1,
        }
    }
    s
}
