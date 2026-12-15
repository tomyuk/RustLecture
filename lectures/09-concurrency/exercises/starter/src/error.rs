//! ライブラリが返すエラー型。
//!
//! `thiserror` の derive は、`Display` と `std::error::Error` の実装を生成する。
//! 手で書いた場合と同じコードになるので、生成されたものは普通の Rust の型として扱える。

use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// 一行が読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ParseErrorKind {
    /// `|` がない。
    #[error("区切り文字 | がありません")]
    MissingSeparator,
    /// レベルかメッセージが空。
    #[error("レベルまたはメッセージが空です")]
    EmptyField,
    /// 知らないレベル。どの表記だったかを持つ。
    #[error("不明なレベル {0:?} です")]
    UnknownLevel(String),
}

/// 何行目が、なぜ読めなかったか。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{line}行目: {kind}")]
pub struct ParseError {
    /// 1始まりの行番号。空行や注釈行も数える。
    pub line: usize,
    /// 理由。
    pub kind: ParseErrorKind,
}

/// ファイルから読み込むときの失敗。
#[derive(Debug, Error)]
pub enum LoadError {
    /// ファイルを読めなかった。どのファイルかを `path` に残す。
    ///
    /// `#[source]` を付けると、`Error::source()` で元の `io::Error` をたどれる。
    #[error("{} を読めません", path.display())]
    Io {
        /// 読もうとしたファイル。
        path: PathBuf,
        /// 元の入出力エラー。
        #[source]
        source: io::Error,
    },
    /// 内容が不正だった（`Policy::Stop` のとき）。
    ///
    /// `#[from]` は `From<ParseError> for LoadError` を生成するので、`?` で変換できる。
    #[error(transparent)]
    Parse(#[from] ParseError),
}
