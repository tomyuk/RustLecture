//! 動作例（完成例の main.rs と同じ内容）。
//!
//! 第3回の段階の logsum。固定の本文を借用で切り分けて表示する。

use logsum::line::{content_lines, longest_message, normalize_level, split_line};

const SAMPLE: &str = "# 第3回のサンプル\nINFO|起動しました\nwarn|再試行します\n\nERROR|設定ファイル config.toml が見つかりません\n";

fn main() {
    // views の各要素は SAMPLE（'static な文字列）を借りている。
    let views: Vec<_> = content_lines(SAMPLE)
        .into_iter()
        .filter_map(split_line)
        .collect();
    for view in &views {
        // レベルの表記ゆれは、所有する String を作ってから書き換える。
        let mut level = view.level.to_string();
        normalize_level(&mut level);
        println!("{level}: {}", view.message);
    }
    if let Some(message) = longest_message(&views) {
        println!("最長: {message}");
    }
}
