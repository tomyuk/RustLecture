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

use std::io::{self, Write};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}
impl Summary {
    pub fn render(&self) -> String {
        format!(
            "INFO={} WARN={} ERROR={}\n",
            self.info, self.warn, self.error
        )
    }
}
pub trait SummarySink {
    type Error;
    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error>;
}
#[derive(Default)]
pub struct MemorySink {
    pub values: Vec<String>,
}
impl SummarySink for MemorySink {
    type Error = std::convert::Infallible;
    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error> {
        self.values.push(summary.render());
        Ok(())
    }
}
pub struct WriterSink<W: Write>(pub W);
impl<W: Write> SummarySink for WriterSink<W> {
    type Error = io::Error;
    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error> {
        self.0.write_all(summary.render().as_bytes())
    }
}
pub fn summarize(records: &[Record]) -> Summary {
    let mut result = Summary {
        info: 0,
        warn: 0,
        error: 0,
    };
    for record in records {
        match record.level {
            Level::Info => result.info += 1,
            Level::Warn => result.warn += 1,
            Level::Error => result.error += 1,
        }
    }
    result
}
pub fn publish<S: SummarySink>(records: &[Record], sink: &mut S) -> Result<(), S::Error> {
    sink.emit(&summarize(records))
}
pub fn publish_dyn(
    records: &[Record],
    sink: &mut dyn SummarySink<Error = io::Error>,
) -> io::Result<()> {
    sink.emit(&summarize(records))
}
