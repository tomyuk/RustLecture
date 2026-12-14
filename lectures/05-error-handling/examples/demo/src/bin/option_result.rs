//! 第4節：Option と Result の間を行き来する変換。
use logsum::model::Record;
use logsum::parse::*;

fn main() {
    let lines = ["INFO|起動", "WARN|注意"];

    // Option → Result：ok_or / ok_or_else で「None のときの失敗」を与える。
    let third: Result<&str, String> = lines
        .get(2)
        .copied()
        .ok_or_else(|| "3行目がない".to_string());
    println!("{third:?}");

    // Result → Option：ok() で失敗の理由を捨てる。「あれば使う」で十分なときだけ。
    let parsed: Vec<Record> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| parse_line(l, i + 1).ok())
        .collect();
    println!("parsed={}", parsed.len());

    // map_err：失敗の型を変える。理由を文字列にして上へ渡す。
    let as_text: Result<Record, String> = parse_line("BAD|x", 1).map_err(|e| e.to_string());
    println!("{as_text:?}");

    // and_then：成功したときだけ、次の失敗しうる処理へつなぐ。
    let level_len = parse_line("ERROR|停止", 1)
        .map_err(|e| e.to_string())
        .and_then(|r| r.message.chars().next().ok_or("空".to_string()));
    println!("{level_len:?}");

    // unwrap_or：失敗したときの代わりの値。unwrap_or_else なら、値を作る処理を失敗時だけ動かせる。
    let count: usize = "x".parse().unwrap_or(0);
    let label = parse_line("BAD|x", 1).map_or_else(|e| format!("invalid: {e}"), |r| r.message);
    println!("count={count} label={label}");
}
