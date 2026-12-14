// 借用している値を、借用が終わる前に関数へムーブする。
// 期待する診断：error[E0505]: cannot move out of `line` because it is borrowed
fn consume(line: String) -> usize {
    line.len()
}

fn main() {
    let line = String::from("INFO|起動");
    let level = &line[..4]; // line の一部を借りる
    let size = consume(line); // 所有権を渡すと、level の参照先がなくなる
    println!("{level} {size}");
}
