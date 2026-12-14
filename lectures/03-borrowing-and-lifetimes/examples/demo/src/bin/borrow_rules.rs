//! 借用の規則を、最後の使用箇所に注目して確かめる。
//! 実行: cargo run --locked --bin borrow_rules

fn main() {
    let mut record = String::from("INFO|起動");

    // 共有参照はいくつ作ってもよい。どちらも読むだけ。
    let a = &record;
    let b = &record;
    println!("a={a} b={b}"); // a と b の最後の使用。共有借用はここで終わる

    // 共有借用が終わっているので、可変借用を作れる。
    let writer = &mut record;
    writer.push_str(" [checked]"); // writer の最後の使用

    // 可変借用も終わったので、所有者 record から再び読める。
    println!("record={record}");

    // 可変参照を順番に作るのは問題ない。同時に「使う」期間が重ならなければよい。
    let first = &mut record;
    first.push('!');
    let second = &mut record; // first はもう使わないので作れる
    second.push('?');
    println!("record={record}");
}
