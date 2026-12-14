use lecture03_reference::*;

fn main() {
    // line がこの文字列の所有者。以下の関数はどれも所有権を受け取らない。
    let mut line = String::from("INFO|起動しました");
    // level と message は line の一部への共有参照。
    let (level, message) = split_record(&line).expect("固定例は有効");
    println!("level={level} message={message}"); // 共有借用の最後の使用
    // 共有借用が終わったので、可変参照を渡して変更できる。
    mark_in_place(&mut line);
    println!("{line}");
}
