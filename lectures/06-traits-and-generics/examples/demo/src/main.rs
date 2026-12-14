//! 動作例（完成例の main.rs と同じ内容）。
//!
//! 第6回の段階の logsum。`logsum PATH [--skip]` で読み、集計結果を標準出力に書く。

use std::io;
use std::path::PathBuf;

use anyhow::{Context, bail};
use logsum::parse::{Policy, load};
use logsum::sink::{WriterSink, publish};
use logsum::summary::Summary;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let Some(path) = args.next().map(PathBuf::from) else {
        bail!("使い方: logsum PATH [--skip]");
    };
    let policy = match args.next() {
        None => Policy::Stop,
        Some(flag) if flag == "--skip" => Policy::Skip,
        Some(other) => bail!("知らないオプション {other:?} です"),
    };
    let parsed =
        load(&path, policy).with_context(|| format!("{} の集計に失敗しました", path.display()))?;
    let summary = Summary::from_parsed(&parsed);
    // 標準出力のロックを取ってから WriterSink に渡す。ロックは sink と同じ期間だけ保持される。
    let mut sink = WriterSink(io::stdout().lock());
    publish(&summary, &mut sink).context("結果を書き出せませんでした")?;
    Ok(())
}
