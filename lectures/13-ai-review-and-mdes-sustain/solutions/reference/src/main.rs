//! logsum のエントリポイント。引数を解析し、ライブラリの `app::run` に渡し、判定を終了コードに変える。

use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;
use logsum::gate::Verdict;
use logsum::{app, cli::Args};

fn main() -> anyhow::Result<ExitCode> {
    // 引数が不正なら、clap が使い方を表示して終了コード2で終わる。
    let args = Args::parse();
    let mut out = io::stdout().lock();
    // 読み込み・出力の失敗は ? で Err になり、anyhow が表示して終了コード1になる。
    let verdict = app::run(&args, &mut out)?;
    // バッファに残った出力の失敗も見逃さないよう、判定より先に flush する。
    out.flush()?;
    if let Verdict::Fail { level, count } = verdict {
        eprintln!("logsum: {} 以上の記録が {count} 件あります", level.label());
    }
    Ok(ExitCode::from(verdict.exit_code()))
}
