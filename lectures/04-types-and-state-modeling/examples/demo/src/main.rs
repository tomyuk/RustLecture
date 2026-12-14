//! 動作例（完成例の main.rs と同じ内容）。
//!
//! 第4回の段階の logsum。固定の本文を Record に変換し、最終状態を表示する。

use logsum::model::read_records;

const SAMPLE: &str = "# 第4回のサンプル\nINFO|起動しました\nwarn|再試行します\nDEBUG|この行は読めない\nERROR|設定ファイル config.toml が見つかりません\n";

fn main() {
    let (records, state) = read_records(SAMPLE);
    for record in &records {
        println!("{}: {}", record.level.label(), record.message);
    }
    println!("状態: {state:?}");
}
