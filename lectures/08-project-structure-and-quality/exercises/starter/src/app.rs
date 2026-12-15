//! 引数を受け取ってから出力するまでの流れ。`main.rs` から呼ばれる。

// 配布用の未実装版。実装が進むと不要になる警告を、この module に限って抑えている。
#![allow(unused)]

use std::io::Write;

use anyhow::Context;

use crate::cli::{Args, Format};
use crate::output::{Report, write_json, write_text};
use crate::parse::{Parsed, load};
use crate::query::{at_least, top_messages};
use crate::summary::Summary;

/// 複数の読み込み結果を一つにまとめる。`parts` の所有権を受け取り、中身を移動する。
pub fn merge(parts: Vec<Parsed>) -> Parsed {
    todo!("第8回: merge を実装する")
}

/// ファイルを順に読む。第9回でこの部分を並行版に差し替える。
pub fn load_all(args: &Args) -> anyhow::Result<Vec<Parsed>> {
    todo!("第8回: load_all を実装する")
}

/// 読み込み済みの結果から出力を作る。ファイルを読まないので、テストから直接呼べる。
pub fn report(args: &Args, parsed: &Parsed, out: &mut dyn Write) -> anyhow::Result<()> {
    todo!("第8回: report を実装する")
}

/// CLI全体の処理。
pub fn run(args: &Args, out: &mut dyn Write) -> anyhow::Result<()> {
    todo!("第8回: run を実装する")
}
