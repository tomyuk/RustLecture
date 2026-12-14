//! 引数を受け取ってから出力するまでの流れ。`main.rs` から呼ばれる。

use std::io::Write;

use anyhow::Context;

use crate::batch::{load_rayon, load_scoped};
use crate::cli::{Args, Format, Mode};
use crate::output::{Report, write_json, write_text};
use crate::parse::{Parsed, load};
use crate::query::{at_least, top_messages};
use crate::summary::Summary;

/// 複数の読み込み結果を一つにまとめる。`parts` の所有権を受け取り、中身を移動する。
pub fn merge(parts: Vec<Parsed>) -> Parsed {
    let mut merged = Parsed::default();
    for mut part in parts {
        // append は part の要素を移動し、part 側を空にする。文字列の複製は起きない。
        merged.records.append(&mut part.records);
        merged.rejected.append(&mut part.rejected);
    }
    merged
}

/// ファイルを読む。`--mode` に応じて順次版・並行版を選ぶ。
pub fn load_all(args: &Args) -> anyhow::Result<Vec<Parsed>> {
    match args.mode {
        Mode::Sequential => load_sequential(args),
        // 並行版の LoadError にはファイル名が入っているので、ここでは文脈だけ足す。
        Mode::Scoped => load_scoped(&args.paths, args.policy()).context("集計に失敗しました"),
        Mode::Rayon => load_rayon(&args.paths, args.policy()).context("集計に失敗しました"),
    }
}

/// ファイルを一つずつ順に読む。
fn load_sequential(args: &Args) -> anyhow::Result<Vec<Parsed>> {
    args.paths
        .iter()
        .map(|path| {
            load(path, args.policy())
                .with_context(|| format!("{} の集計に失敗しました", path.display()))
        })
        // Result の Iterator は Vec<_> ではなく Result<Vec<_>, _> に collect できる。最初の Err で止まる。
        .collect()
}

/// 読み込み済みの結果から出力を作る。ファイルを読まないので、テストから直接呼べる。
pub fn report(args: &Args, parsed: &Parsed, out: &mut dyn Write) -> anyhow::Result<()> {
    let summary = Summary::from_parsed(parsed);
    let serious: Vec<_> = at_least(&parsed.records, args.min_level.into())
        .cloned()
        .collect();
    let top = top_messages(&serious, args.top);
    let report = Report {
        files: args.paths.len(),
        summary: &summary,
        top: &top,
    };
    match args.format {
        Format::Text => write_text(out, &report),
        Format::Json => write_json(out, &report),
    }
    .context("結果を書き出せませんでした")
}

/// CLI全体の処理。
pub fn run(args: &Args, out: &mut dyn Write) -> anyhow::Result<()> {
    let parsed = merge(load_all(args)?);
    report(args, &parsed, out)
}
