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

use std::{fmt, io, path::Path};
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
#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Parse(ParseError),
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "input: {e}"),
            Self::Parse(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Parse(e) => Some(e),
        }
    }
}
impl From<io::Error> for LoadError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<ParseError> for LoadError {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}
pub fn parse_line(line: &str, number: usize) -> Result<Record, ParseError> {
    let fail = |reason| ParseError {
        line: number,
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
}
pub fn parse_text(text: &str) -> Result<Vec<Record>, ParseError> {
    text.lines()
        .enumerate()
        .map(|(i, line)| parse_line(line, i + 1))
        .collect()
}
pub fn load_records(path: &Path) -> Result<Vec<Record>, LoadError> {
    let text = std::fs::read_to_string(path)?;
    Ok(parse_text(&text)?)
}

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};
pub const MAX_FILES: usize = 32;
#[derive(Debug)]
pub enum BatchError {
    TooManyFiles,
    WorkerPanic,
    Load { index: usize, source: LoadError },
}
pub fn parallel(paths: &[PathBuf]) -> Result<Vec<Record>, BatchError> {
    if paths.len() > MAX_FILES {
        return Err(BatchError::TooManyFiles);
    }
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| thread::spawn(move || load_records(&path)))
        .collect();
    let mut records = Vec::new();
    let mut failure = None;
    for (index, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok(mut part)) => records.append(&mut part),
            Ok(Err(source)) => {
                if failure.is_none() {
                    failure = Some(BatchError::Load { index, source });
                }
            }
            Err(_) => {
                if failure.is_none() {
                    failure = Some(BatchError::WorkerPanic);
                }
            }
        }
    }
    match failure {
        Some(error) => Err(error),
        None => Ok(records),
    }
}
pub fn shared_count(paths: &[PathBuf]) -> Result<usize, String> {
    if paths.len() > MAX_FILES {
        return Err(String::from("too many files"));
    }
    let count = Arc::new(Mutex::new(0_usize));
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| {
            let count = Arc::clone(&count);
            thread::spawn(move || -> Result<(), String> {
                let records = load_records(&path).map_err(|e| e.to_string())?;
                let mut total = count.lock().map_err(|_| String::from("poisoned"))?;
                *total += records.len();
                Ok(())
            })
        })
        .collect();
    let mut failure = None;
    for handle in handles {
        match handle.join() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                failure.get_or_insert(e);
            }
            Err(_) => {
                failure.get_or_insert(String::from("worker panic"));
            }
        }
    }
    if let Some(error) = failure {
        return Err(error);
    }
    let total = *count.lock().map_err(|_| String::from("poisoned"))?;
    Ok(total)
}
pub fn channel_count(paths: &[PathBuf]) -> Result<usize, String> {
    if paths.len() > MAX_FILES {
        return Err(String::from("too many files"));
    }
    let (tx, rx) = mpsc::channel();
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| {
            let tx = tx.clone();
            thread::spawn(move || {
                let result = load_records(&path)
                    .map(|r| r.len())
                    .map_err(|e| e.to_string());
                let _ = tx.send(result);
            })
        })
        .collect();
    drop(tx);
    let mut total = 0;
    let mut failure = None;
    for result in rx {
        match result {
            Ok(n) => total += n,
            Err(e) => {
                failure.get_or_insert(e);
            }
        }
    }
    for handle in handles {
        if handle.join().is_err() {
            failure.get_or_insert(String::from("worker panic"));
        }
    }
    failure.map_or(Ok(total), Err)
}
