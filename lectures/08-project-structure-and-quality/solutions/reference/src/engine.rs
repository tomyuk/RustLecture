use crate::{Level, Record};
#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}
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
