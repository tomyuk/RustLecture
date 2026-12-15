//! コマンドライン引数の定義。`clap` の derive で、構造体から解析器と `--help` を生成する。

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use crate::model::Level;
use crate::parse::Policy;

/// `LEVEL|message` 形式のログを検証・抽出・集計する。
#[derive(Debug, Clone, Parser)]
#[command(name = "logsum", version)]
pub struct Args {
    /// 読み込むログファイル。複数指定すると合算する。
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,

    /// 不正な行を読み飛ばして続ける（既定は最初の不正な行で止める）。
    #[arg(long)]
    pub skip: bool,

    /// 頻出メッセージの対象にする最低レベル。
    #[arg(long, value_enum, default_value_t = LevelArg::Warn)]
    pub min_level: LevelArg,

    /// 頻出メッセージを何件表示するか。0なら表示しない。
    #[arg(long, default_value_t = 3)]
    pub top: usize,

    /// 出力形式。
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub format: Format,

    /// 複数ファイルの読み込み方。
    #[arg(long, value_enum, default_value_t = Mode::Sequential)]
    pub mode: Mode,

    /// 1ファイルあたりの待ち時間の上限（ミリ秒）。指定すると非同期の読み込みを使い、
    /// 上限を超えたファイルを失敗として報告する。
    #[arg(long, value_name = "MS")]
    pub timeout_ms: Option<u64>,

    /// このレベル以上の記録が一件でもあれば、結果を出力したあと終了コード3で終わる。
    /// CIで「ERROR があればジョブを失敗にする」ために使う。
    #[arg(long, value_enum, value_name = "LEVEL")]
    pub fail_on: Option<LevelArg>,
}

impl Args {
    /// `--skip` の有無を `Policy` に直す。
    pub fn policy(&self) -> Policy {
        if self.skip {
            Policy::Skip
        } else {
            Policy::Stop
        }
    }
}

/// コマンドラインで指定するレベル。
///
/// `model::Level` に直接 `ValueEnum` を付けず、CLI用の型を分けている。
/// こうするとライブラリの中心の型が、引数解析の都合（表記や既定値）に引きずられない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum LevelArg {
    /// INFO 以上。
    Info,
    /// WARN 以上。
    Warn,
    /// ERROR のみ。
    Error,
}

impl From<LevelArg> for Level {
    fn from(arg: LevelArg) -> Self {
        match arg {
            LevelArg::Info => Level::Info,
            LevelArg::Warn => Level::Warn,
            LevelArg::Error => Level::Error,
        }
    }
}

/// 出力形式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// 人が読む形式。
    Text,
    /// 他のプログラムが読む形式。
    Json,
}

/// 複数ファイルの読み込み方。
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    /// 一つずつ順に読む。
    Sequential,
    /// `std::thread::scope` でファイルごとにスレッドを立てる。
    Scoped,
    /// `rayon` のスレッドプールに任せる。
    Rayon,
}
