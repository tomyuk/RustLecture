//! 集計結果の出力先を trait で抽象化する。

use std::convert::Infallible;
use std::io::{self, Write};

use crate::summary::Summary;

/// 集計結果を受け取る出力先。
///
/// 出力先ごとに失敗の型が違うので、関連型 `Error` で実装側に決めさせる。
/// メモリへの書き込みは失敗しないので `Infallible`、ファイルや標準出力は `io::Error` になる。
pub trait Sink {
    /// 書き込みの失敗を表す型。
    type Error;

    /// 1件の集計結果を書く。
    fn write_summary(&mut self, summary: &Summary) -> Result<(), Self::Error>;
}

/// テスト用に、書かれた内容をメモリに残す出力先。
#[derive(Debug, Default)]
pub struct MemorySink {
    /// 書かれた順の集計結果。
    pub written: Vec<Summary>,
}

impl Sink for MemorySink {
    type Error = Infallible;

    fn write_summary(&mut self, summary: &Summary) -> Result<(), Infallible> {
        // Summary は Copy なので、* で値を複製して保存できる。
        self.written.push(*summary);
        Ok(())
    }
}

/// `Write` を実装する任意の書き込み先（標準出力、ファイル、`Vec<u8>`）に一行で書く。
///
/// 型パラメータ `W` は、具体的な書き込み先をコンパイル時に決める。
/// `dyn Write` と違い、呼び出しは静的に解決される。
#[derive(Debug)]
pub struct TextSink<W: Write>(pub W);

impl<W: Write> Sink for TextSink<W> {
    type Error = io::Error;

    fn write_summary(&mut self, summary: &Summary) -> io::Result<()> {
        writeln!(self.0, "{summary}")
    }
}

/// 集計結果を出力先へ渡す。
///
/// `S: Sink` という境界があるので、`Sink` を実装した型ならどれでも渡せる。
/// 戻り値の失敗の型は、渡した出力先の `S::Error` になる。
pub fn publish<S: Sink>(summary: &Summary, sink: &mut S) -> Result<(), S::Error> {
    // 空の集計も出力する。何も出さないと、成功なのか未実行なのかが区別できない。
    sink.write_summary(summary)
}

/// 出力先を実行時に選ぶ場合の版。`dyn Sink` は関連型を固定しないと作れない。
pub fn publish_dyn(summary: &Summary, sink: &mut dyn Sink<Error = io::Error>) -> io::Result<()> {
    sink.write_summary(summary)
}
