//! logsum のエントリポイント。引数を解析し、ライブラリの `app::run` に渡すだけにする。

use std::io::{self, Write};

use clap::Parser;
use logsum::{app, cli::Args};

fn main() -> anyhow::Result<()> {
    // 引数が不正なら、clap が使い方を表示して終了コード2で終わる。
    let args = Args::parse();
    let mut out = io::stdout().lock();
    app::run(&args, &mut out)?;
    // バッファに残った出力の失敗も見逃さないよう、明示的に flush する。
    out.flush()?;
    Ok(())
}
