//! 動作例（完成例の main.rs と同じ内容）。
//!
//! 第7回の段階の logsum。`logsum PATH [--skip]` で読み、集計と頻出する警告以上のメッセージを表示する。

use std::io;
use std::path::PathBuf;

use anyhow::{Context, bail};
use logsum::model::Level;
use logsum::parse::{Policy, load};
use logsum::query::{at_least, top_messages};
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
    let mut sink = WriterSink(io::stdout().lock());
    publish(&Summary::from_parsed(&parsed), &mut sink).context("結果を書き出せませんでした")?;
    // WARN 以上だけを集めてから頻出順に並べる。cloned で Record を複製して Vec を作る。
    let serious: Vec<_> = at_least(&parsed.records, Level::Warn).cloned().collect();
    for (message, count) in top_messages(&serious, 3) {
        println!("{count:>3} {message}");
    }
    Ok(())
}
