//! logsum：`LEVEL|message` 形式のログを読み、検証・抽出・集計するCLI。
//!
//! 第5回の段階では、読めない行を「なぜ読めないか」付きの `ParseError` で報告する。
//! 不正な行で止めるか、記録して続けるかは `Policy` で呼び出し元が選ぶ。
//! ライブラリ側のエラー型は `thiserror` で定義し、CLI側（main.rs）は `anyhow` で文脈を足す。

pub mod error;
pub mod line;
pub mod model;
pub mod parse;
