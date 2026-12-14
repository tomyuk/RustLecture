//! 第6回の題材：集計と出力先を trait で切り離す。
//!
//! `summarize` は件数を数えるだけで、どこへ書くかを知らない。
//! 書き先は `SummarySink` を実装した型が引き受ける。
//! 本体（集計）と周辺（出力）の境界が、この trait の一つのメソッドになっている。

/// ログの重要度。`Copy` なので、値を渡しても元の変数は使い続けられる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warn,
    Error,
}

/// 一行分のログ。`message` は `String` を所有する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: Level,
    pub message: String,
}

impl Record {
    /// `message` の所有権を受け取って `Record` を作る。
    pub fn new(level: Level, message: String) -> Self {
        Self { level, message }
    }

    /// `&self` で読むだけ。`Level` は `PartialEq` を derive しているので `==` が使える。
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

use std::io::{self, Write};

/// 集計結果。三つの `usize` だけなので `Copy` にできる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}

impl Summary {
    /// 表示用の文字列を作る。出力先に依存しない「形式」はここで決める。
    pub fn render(&self) -> String {
        format!(
            "INFO={} WARN={} ERROR={}\n",
            self.info, self.warn, self.error
        )
    }
}

/// 集計結果を受け取る出力先。
///
/// 必要な操作は `emit` 一つだけ。失敗の型は実装ごとに異なるので、
/// 関連型 `Error` として実装側に選ばせる。
pub trait SummarySink {
    /// この出力先が返しうる失敗。メモリなら失敗しない、ファイルなら `io::Error`。
    type Error;

    /// `&mut self`：出力先は書くたびに自分の状態（バッファ、ファイル位置）を変える。
    /// `&Summary`：集計結果は読むだけなので借用で受け取る。
    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error>;
}

/// テスト用の出力先。書いた文字列を `Vec` に貯める。
#[derive(Default)]
pub struct MemorySink {
    pub values: Vec<String>,
}

impl SummarySink for MemorySink {
    // `Infallible` は値を一つも持たない型。`Err` を作れないので、失敗しないことが型に残る。
    // Rust 1.100 以降、`Infallible` は never 型 `!` の別名になった。書き方はこのままでよい。
    type Error = std::convert::Infallible;

    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error> {
        self.values.push(summary.render());
        Ok(())
    }
}

/// 任意の `Write`（ファイル、標準出力、`Vec<u8>`）を包む出力先。
///
/// `W` は型引数なので、`WriterSink<File>` と `WriterSink<Vec<u8>>` は別の型になる。
/// フィールドが `pub` なのは、テストで書き込まれたバイト列を読み返すため。
pub struct WriterSink<W: Write>(pub W);

impl<W: Write> SummarySink for WriterSink<W> {
    type Error = io::Error;

    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error> {
        // `write` は一部だけ書いて成功を返すことがある。`write_all` は全部書くか失敗するか。
        // 失敗は `?` も `unwrap` も使わず、そのまま呼び出し元へ返す。
        self.0.write_all(summary.render().as_bytes())
    }
}

/// 件数を数える。入出力を一切含まない純粋な計算。
pub fn summarize(records: &[Record]) -> Summary {
    let mut result = Summary {
        info: 0,
        warn: 0,
        error: 0,
    };
    for record in records {
        // `match` は網羅性を検査する。`Level` に値を足すと、ここがコンパイルエラーになる。
        match record.level {
            Level::Info => result.info += 1,
            Level::Warn => result.warn += 1,
            Level::Error => result.error += 1,
        }
    }
    result
}

/// 静的ディスパッチ版。`S` は呼び出しごとに具体的な型に置き換わる（単相化）。
///
/// 戻り値の失敗型は `S::Error`。`MemorySink` なら `Infallible`、
/// `WriterSink<File>` なら `io::Error` と、出力先の型がそのまま残る。
pub fn publish<S: SummarySink>(records: &[Record], sink: &mut S) -> Result<(), S::Error> {
    sink.emit(&summarize(records))
}

/// 動的ディスパッチ版。`dyn SummarySink` は実行時に vtable 経由で `emit` を呼ぶ。
///
/// trait object では関連型を固定する必要がある（`Error = io::Error`）。
/// 固定しないと、`emit` の戻り値の型がコンパイル時に決まらない（E0191）。
pub fn publish_dyn(
    records: &[Record],
    sink: &mut dyn SummarySink<Error = io::Error>,
) -> io::Result<()> {
    sink.emit(&summarize(records))
}
