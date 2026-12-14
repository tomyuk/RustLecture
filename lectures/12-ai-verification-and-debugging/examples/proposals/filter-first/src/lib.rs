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

use std::fmt;
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub reason: &'static str,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}
impl std::error::Error for ParseError {}
pub fn parse_text(text: &str) -> Result<Vec<Record>, ParseError> {
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let fail = |reason| ParseError {
                line: i + 1,
                reason,
            };
            let (level, message) = line
                .split_once('|')
                .ok_or_else(|| fail("missing delimiter"))?;
            let level = match level {
                "INFO" => Level::Info,
                "WARN" => Level::Warn,
                "ERROR" => Level::Error,
                _ => return Err(fail("unknown level")),
            };
            if message.is_empty() {
                return Err(fail("empty message"));
            }
            Ok(Record::new(level, message.to_owned()))
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}

#[derive(Debug)]
pub struct Config {
    pub path: std::path::PathBuf,
    pub minimum: Level,
}
#[derive(Debug)]
pub struct UsageError;
pub fn parse_args(args: &[std::ffi::OsString]) -> Result<Config, UsageError> {
    let (minimum, path) = match args {
        [path] if path != "--min-level" => (Level::Info, path),
        [flag, level, path] if flag == "--min-level" => {
            let minimum = match level.to_str() {
                Some("INFO") => Level::Info,
                Some("WARN") => Level::Warn,
                Some("ERROR") => Level::Error,
                _ => return Err(UsageError),
            };
            (minimum, path)
        }
        _ => return Err(UsageError),
    };
    Ok(Config {
        path: path.into(),
        minimum,
    })
}
pub fn summarize_filtered(text: &str, minimum: Level) -> Result<Summary, ParseError> {
    let kept = text
        .lines()
        .filter(|line| {
            let level = match line.split_once('|') {
                Some(("INFO", _)) => Level::Info,
                Some(("WARN", _)) => Level::Warn,
                Some(("ERROR", _)) => Level::Error,
                _ => return false,
            };
            level >= minimum
        })
        .collect::<Vec<_>>()
        .join("\n");
    let records = parse_text(&kept)?;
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
    Ok(result)
}
pub fn write_summary(out: &mut dyn std::io::Write, s: &Summary) -> std::io::Result<()> {
    writeln!(out, "INFO={} WARN={} ERROR={}", s.info, s.warn, s.error)
}
