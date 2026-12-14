//! logsum：`LEVEL|message` 形式のログを読み、検証・抽出・集計するCLI。
//!
//! 第8回でcrateを「ライブラリ」と「薄いバイナリ」に分けた。第9回で複数ファイルの並行読み込み（[`batch`]）を、
//! 第10回で待ち時間に上限を付けた非同期の読み込み（[`fetch`]）を足した。
//! `main.rs` は引数を解析して [`app::run`] を呼ぶだけで、処理の本体はすべてこのライブラリにある。
//!
//! module の依存は一方向にそろえている。
//!
//! ~~~text
//! cli → app → (parse, summary, query, output) → model → line
//!                       ↑
//!                     error
//! ~~~
//!
//! ```
//! use logsum::parse::{Policy, parse_text};
//! use logsum::summary::Summary;
//!
//! let parsed = parse_text("INFO|ok\nERROR|ng\n", Policy::Stop).unwrap();
//! assert_eq!(Summary::from_parsed(&parsed).to_string(), "INFO=1 WARN=0 ERROR=1 rejected=0");
//! ```

pub mod app;
pub mod batch;
pub mod cli;
pub mod error;
pub mod fetch;
pub mod gate;
pub mod line;
pub mod model;
pub mod output;
pub mod parse;
pub mod query;
pub mod sink;
pub mod summary;

// よく使う型を crate の根から再公開する。利用者は `logsum::Record` と書け、
// 型がどの module にあるかを知らずに済む。module を分け直しても、この名前は変わらない。
pub use error::{LoadError, ParseError};
pub use model::{Level, Record};
pub use parse::{Parsed, Policy};
pub use summary::Summary;
