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

#[derive(Debug, PartialEq, Eq)]
pub enum JobState {
    Pending,
    Running,
    Done { count: usize },
    Failed { reason: String },
}
#[allow(unused_variables)]
pub fn state_label(state: &JobState) -> &'static str {
    todo!("第4回: state_labelを実装してください")
}
#[allow(unused_variables)]
pub fn completed_count(state: &JobState) -> Option<usize> {
    todo!("第4回: completed_countを実装してください")
}
#[allow(unused_variables)]
pub fn finish(records: &[Record]) -> JobState {
    todo!("第4回: finishを実装してください")
}
