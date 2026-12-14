//! 第9回の題材：複数のログファイルをスレッドで並行に読み、結果をまとめる。
//!
//! 同じ集計を二つの方式で書いている。
//! `shared_count` は `Arc<Mutex<_>>` で一つのカウンタを共有し、
//! `channel_count` は `mpsc` で各スレッドの結果を受信側へ送る。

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

// ---- 第9回：並行処理 ----------------------------------------------------
// 上の型と関数（Record、parse_text、load_records）は第5回までと同じもの。
// ここから下が今回の題材で、複数のファイルをスレッドで並行に読む。

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};

/// 一度に起動するスレッドの上限。ファイルごとに一つ起動するので、
/// 入力が多すぎるとスレッドを作りすぎる。上限を超えたら起動前に断る。
pub const MAX_FILES: usize = 32;

/// 並行読み込みの失敗。どのファイルで失敗したかを `index` で残す。
#[derive(Debug)]
pub enum BatchError {
    TooManyFiles,
    /// ワーカースレッドがパニックした（`join` が `Err` を返した）。
    WorkerPanic,
    Load {
        index: usize,
        source: LoadError,
    },
}

/// ファイルごとにスレッドを起動し、入力順に結果をつなげる。
pub fn parallel(paths: &[PathBuf]) -> Result<Vec<Record>, BatchError> {
    if paths.len() > MAX_FILES {
        return Err(BatchError::TooManyFiles);
    }
    // cloned() で PathBuf を複製し、move クロージャに所有権ごと渡す。
    // thread::spawn は 'static を要求するので、paths（借用）をそのまま渡すことはできない。
    // collect() でここで全スレッドを起動しきる。遅延したままだと一つずつ逐次に動く。
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| thread::spawn(move || load_records(&path)))
        .collect();
    let mut records = Vec::new();
    let mut failure = None;
    // join は起動した順に待つ。終わる順はばらばらでも、結果は入力順に並ぶ。
    for (index, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            // Ok(Ok(..))：スレッドが正常に終わり、読み込みも成功した。
            Ok(Ok(mut part)) => records.append(&mut part),
            // Ok(Err(..))：スレッドは正常に終わったが、読み込みが失敗した。
            Ok(Err(source)) => {
                // 最初の失敗だけ覚える。return せずに残りの join を続け、
                // 起動したスレッドを放置しない。
                if failure.is_none() {
                    failure = Some(BatchError::Load { index, source });
                }
            }
            // Err(..)：スレッドがパニックした。
            Err(_) => {
                if failure.is_none() {
                    failure = Some(BatchError::WorkerPanic);
                }
            }
        }
    }
    // 一つでも失敗していれば、部分的な結果を成功として返さない。
    match failure {
        Some(error) => Err(error),
        None => Ok(records),
    }
}

/// 共有状態方式：全スレッドが一つのカウンタに加算する。
pub fn shared_count(paths: &[PathBuf]) -> Result<usize, String> {
    if paths.len() > MAX_FILES {
        return Err(String::from("too many files"));
    }
    // Arc：カウンタの所有者を複数のスレッドで共有する（参照カウントは原子的に増減）。
    // Mutex：中の usize に同時に一つのスレッドだけが触れるようにする。
    let count = Arc::new(Mutex::new(0_usize));
    let handles: Vec<_> = paths
        .iter()
        .cloned()
        .map(|path| {
            // Arc::clone はカウンタ本体を複製しない。参照カウントを一つ増やすだけ。
            let count = Arc::clone(&count);
            thread::spawn(move || -> Result<(), String> {
                // 読み込みと解析はロックの外で行う。ロック中に I/O をすると、
                // 他のスレッドがその間ずっと待たされる。
                let records = load_records(&path).map_err(|e| e.to_string())?;
                // lock() が Err になるのは、ロックを持ったスレッドがパニックしたとき（poison）。
                let mut total = count.lock().map_err(|_| String::from("poisoned"))?;
                *total += records.len();
                Ok(())
                // ここで total（MutexGuard）が drop され、ロックが外れる。
            })
        })
        .collect();
    let mut failure = None;
    for handle in handles {
        match handle.join() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                // get_or_insert：まだ None なら e を入れる。最初の失敗だけが残る。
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
    // 全スレッドを join した後なので、ここでロックを取り合う相手はいない。
    let total = *count.lock().map_err(|_| String::from("poisoned"))?;
    Ok(total)
}

/// メッセージ方式：各スレッドが自分の件数を送り、受信側が合計する。
pub fn channel_count(paths: &[PathBuf]) -> Result<usize, String> {
    if paths.len() > MAX_FILES {
        return Err(String::from("too many files"));
    }
    // tx（送信側）は複製できる。rx（受信側）は一つだけ。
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
                // 受信側が先に drop されていると send は失敗する。ここではそれを無視してよい。
                let _ = tx.send(result);
            })
        })
        .collect();
    // 元の tx を落とす。これを忘れると、下の for が「まだ送信者がいる」と待ち続ける。
    drop(tx);
    let mut total = 0;
    let mut failure = None;
    // 全送信者が drop されると rx の反復が終わる。届く順はスレッドの終了順。
    for result in rx {
        match result {
            Ok(n) => total += n,
            Err(e) => {
                failure.get_or_insert(e);
            }
        }
    }
    // パニックしたスレッドは何も送らないので、join で別に確かめる。
    for handle in handles {
        if handle.join().is_err() {
            failure.get_or_insert(String::from("worker panic"));
        }
    }
    failure.map_or(Ok(total), Err)
}
