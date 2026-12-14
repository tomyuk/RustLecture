//! logsum：`LEVEL|message` 形式のログを読み、検証・抽出・集計するCLI。
//!
//! 第6回で集計結果 `Summary` と出力先の `SummarySink` trait を作った。
//! 第7回では、記録の絞り込み・数え上げ・頻出メッセージの抽出をイテレータとクロージャで書く。

pub mod error;
pub mod line;
pub mod model;
pub mod parse;
pub mod query;
pub mod sink;
pub mod summary;
