//! &mut を関数に渡しても、呼び出し元はその後も使える（再借用）。
//! 実行: cargo run --locked --bin reborrow

fn add_tag(record: &mut String, tag: &str) {
    record.push(' ');
    record.push_str(tag);
}

fn main() {
    let mut record = String::from("INFO|起動");
    let handle = &mut record;
    // handle を渡すとき、コンパイラは &mut *handle という一時的な借用を作る。
    // そのため handle は関数呼び出しの後もまだ使える。
    add_tag(handle, "[checked]");
    add_tag(handle, "[sent]");
    handle.push('.');
    println!("{record}");
}
