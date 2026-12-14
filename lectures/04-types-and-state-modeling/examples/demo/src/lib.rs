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
pub fn state_label(state: &JobState) -> &'static str {
    match state {
        JobState::Pending => "pending",
        JobState::Running => "running",
        JobState::Done { .. } => "done",
        JobState::Failed { .. } => "failed",
    }
}
pub fn completed_count(state: &JobState) -> Option<usize> {
    match state {
        JobState::Done { count } => Some(*count),
        _ => None,
    }
}
pub fn finish(records: &[Record]) -> JobState {
    JobState::Done {
        count: records.len(),
    }
}
