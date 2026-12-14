//! 第7回の題材：ログの列を、借用したまま絞り込み、数え、変更し、最後に消費する。
//!
//! 五つの関数は、要素の受け取り方が全部違う。
//! `select` は `&Record`、`count_*` は `&Record` から `Level` の複製、
//! `redact` は `&mut Record`、`into_messages` は `Record` そのものを扱う。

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
#[allow(unused_variables)]
pub fn select(records: &[Record], minimum: Level) -> Vec<&Record> {
    todo!("第7回: selectを実装してください")
}
#[allow(unused_variables)]
pub fn count_loop(records: &[Record]) -> HashMap<Level, usize> {
    todo!("第7回: count_loopを実装してください")
}
#[allow(unused_variables)]
pub fn count_iter(records: &[Record]) -> HashMap<Level, usize> {
    todo!("第7回: count_iterを実装してください")
}
#[allow(unused_variables)]
pub fn redact(records: &mut [Record]) {
    todo!("第7回: redactを実装してください")
}
#[allow(unused_variables)]
pub fn into_messages(records: Vec<Record>) -> Vec<String> {
    todo!("第7回: into_messagesを実装してください")
}
