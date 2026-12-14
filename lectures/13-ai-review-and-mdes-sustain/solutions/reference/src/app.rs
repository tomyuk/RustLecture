//! 引数を受け取ってから出力するまでの流れ。`main.rs` から呼ばれる。

use std::io::Write;
use std::time::Duration;

use anyhow::Context;

use crate::batch::{load_rayon, load_scoped};
use crate::cli::{Args, Format, Mode};
use crate::fetch::{FileFetch, fetch_all};
use crate::gate::{Verdict, count_at_least, judge};
use crate::model::Level;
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

/// ファイルを読む。`--timeout-ms` があれば非同期版、なければ `--mode` に応じて順次版・並行版を選ぶ。
pub fn load_all(args: &Args) -> anyhow::Result<Vec<Parsed>> {
    if let Some(ms) = args.timeout_ms {
        return load_with_timeout(args, Duration::from_millis(ms));
    }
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
        // 判定と同じ数え方（gate::count_at_least）を使い、JSON と終了コードが食い違わないようにする。
        fail_on: args.fail_on.map(|arg| {
            let level = Level::from(arg);
            (level, count_at_least(&parsed.records, level))
        }),
    };
    match args.format {
        Format::Text => write_text(out, &report),
        Format::Json => write_json(out, &report),
    }
    .context("結果を書き出せませんでした")
}

/// CLI全体の処理。
///
/// 出力を書き終えてから `--fail-on` を判定し、結果を `Verdict` で返す。
/// 読み込みや出力に失敗したときは `Err` で、判定まで進まない（終了コード1が3より優先される）。
pub fn run(args: &Args, out: &mut dyn Write) -> anyhow::Result<Verdict> {
    let parsed = merge(load_all(args)?);
    report(args, &parsed, out)?;
    Ok(judge(&parsed, args.fail_on.map(Level::from)))
}

/// 非同期版。同期の `main` から呼ぶので、ここでランタイムを作り、`block_on` で完了まで待つ。
///
/// ランタイムは `async` の世界と同期の世界の境目にだけ置く。ライブラリの非同期関数の中では作らない。
fn load_with_timeout(args: &Args, limit: Duration) -> anyhow::Result<Vec<Parsed>> {
    let names: Vec<String> = args.paths.iter().map(|p| p.display().to_string()).collect();
    let runtime =
        tokio::runtime::Runtime::new().context("非同期ランタイムを起動できませんでした")?;
    let results = runtime.block_on(fetch_all(FileFetch, names, limit, args.policy()));
    results
        .into_iter()
        .map(|result| result.context("集計に失敗しました"))
        .collect()
}
