use lecture05_reference::*;

fn main() {
    // 固定の入力は正しい形式だと分かっているので、expect に理由を書いて取り出す。
    // 外部から来た入力にはこの書き方をしない（第3節）。
    let records = parse_text("INFO|起動\nWARN|注意").expect("固定例は有効");
    println!("records={}", records.len());
    // 2行目が不正。unwrap_err で Err の中身を取り出し、Display で表示する。
    println!("{}", parse_text("INFO|ok\nBAD|x").unwrap_err());
}
