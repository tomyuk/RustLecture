//! 第7節：失敗する入力を、失敗したまま小さくする（行単位の縮小）。
//!
//! 「この入力だと期待と違う」と分かったら、行を一つずつ取り除いても失敗が続くかを試す。
//! 失敗が続く限り取り除き、残った行が最小の反例になる。ここでは第12回の starter にあった
//! 不具合（読み飛ばした行を ERROR として数える）を、述語として再現して縮める。
use logsum::Level;
use logsum::gate::{Verdict, judge};
use logsum::parse::{Policy, parse_text};

/// 不具合のある判定（第12回の starter の judge と同じ考え方）。
fn buggy(text: &str) -> Verdict {
    let parsed = parse_text(text, Policy::Skip).expect("Skip なので失敗しない");
    let count = parsed
        .records
        .iter()
        .filter(|r| r.level >= Level::Error)
        .count()
        + parsed.rejected.len();
    if count == 0 {
        Verdict::Pass
    } else {
        Verdict::Fail {
            level: Level::Error,
            count,
        }
    }
}

/// 期待と食い違うなら true（＝まだ失敗を再現している）。
fn disagrees(lines: &[&str]) -> bool {
    let text = lines.join("\n");
    let parsed = parse_text(&text, Policy::Skip).expect("Skip なので失敗しない");
    buggy(&text) != judge(&parsed, Some(Level::Error))
}

fn main() {
    let input = [
        "INFO|起動しました",
        "WARN|再試行します",
        "この行は壊れている",
        "INFO|接続しました",
        "WARN|遅延しています",
        "INFO|終了しました",
    ];
    let mut lines: Vec<&str> = input.to_vec();
    assert!(disagrees(&lines), "最初の入力で失敗を再現できること");
    let mut i = 0;
    while i < lines.len() {
        let mut candidate = lines.clone();
        candidate.remove(i);
        if disagrees(&candidate) {
            lines = candidate; // 取り除いても失敗する：この行は原因ではない
        } else {
            i += 1; // 取り除くと失敗が消える：この行は残す
        }
    }
    println!("{} 行 -> {} 行: {lines:?}", input.len(), lines.len());
}
