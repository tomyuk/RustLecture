//! logsum：`LEVEL|message` 形式のログを読み、検証・抽出・集計するCLI。
//!
//! 第6回の段階では、集計結果 `Summary` を作り、その出力先を `SummarySink` trait で差し替えられるようにする。
//! テストではメモリに、CLI では標準出力に書く。どちらも同じ `publish` 関数を通る。

pub mod error;
pub mod line;
pub mod model;
pub mod parse;
pub mod sink;
pub mod summary;
