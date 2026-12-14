//! 参照を保持する構造体（logsum の `LineView`）と、所有する値を比べる。
//! 実行: cargo run --locked --bin record_view

use logsum::line::{LineView, content_lines, split_line};

/// 入力から内容を複製して保持する。入力を捨てた後も使える。
#[derive(Debug)]
struct OwnedRecord {
    level: String,
    message: String,
}

fn to_owned(view: &LineView<'_>) -> OwnedRecord {
    OwnedRecord {
        level: view.level.to_owned(), // ここで初めて文字列を複製する
        message: view.message.to_owned(),
    }
}

fn main() {
    let kept: Vec<OwnedRecord>;
    {
        let text = String::from("INFO|起動\nWARN|再試行\nERROR|停止");
        // content_lines も split_line も text を借りるだけ。文字列の複製は 0 回
        let views: Vec<LineView<'_>> = content_lines(&text)
            .into_iter()
            .filter_map(split_line)
            .collect();
        for view in &views {
            println!("{} {}", view.level, view.message);
        }
        // ERROR だけを外へ持ち出したい。views は text より長く生きられないので複製する。
        kept = views
            .iter()
            .filter(|v| v.level == "ERROR")
            .map(to_owned)
            .collect();
    } // text と views はここで破棄される
    for record in &kept {
        println!("kept: {} {}", record.level, record.message);
    }
}
