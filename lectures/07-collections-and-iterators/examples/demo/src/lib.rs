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

use std::collections::HashMap;
pub fn select(records: &[Record], minimum: Level) -> Vec<&Record> {
    records.iter().filter(|r| r.level >= minimum).collect()
}
pub fn count_loop(records: &[Record]) -> HashMap<Level, usize> {
    let mut counts = HashMap::new();
    for record in records {
        *counts.entry(record.level).or_insert(0) += 1;
    }
    counts
}
pub fn count_iter(records: &[Record]) -> HashMap<Level, usize> {
    records.iter().fold(HashMap::new(), |mut counts, record| {
        *counts.entry(record.level).or_insert(0) += 1;
        counts
    })
}
pub fn redact(records: &mut [Record]) {
    for record in records.iter_mut() {
        if record.level == Level::Error {
            record.message = String::from("[redacted]");
        }
    }
}
pub fn into_messages(records: Vec<Record>) -> Vec<String> {
    records.into_iter().map(|r| r.message).collect()
}
