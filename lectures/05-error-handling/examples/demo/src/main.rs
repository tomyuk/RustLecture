//! 動作例（完成例の main.rs と同じ内容）。
//!
//! 第5回の段階の logsum。`logsum PATH [--skip]` でファイルを読み、件数を表示する。
//!
//! CLI 側は `anyhow::Result` を返す。ライブラリの型付きエラーに「何をしようとしていたか」を足して、
//! 利用者向けのメッセージにまとめる役目を持つ。

use std::path::PathBuf;

use anyhow::{Context, bail};
use logsum::parse::{Policy, load};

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
    // with_context は失敗したときだけクロージャを呼び、文脈の文字列を作る。
    let parsed =
        load(&path, policy).with_context(|| format!("{} の集計に失敗しました", path.display()))?;
    println!("受け付けた行: {}", parsed.records.len());
    for error in &parsed.rejected {
        println!("読み飛ばした行: {error}");
    }
    Ok(())
}
