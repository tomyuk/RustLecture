// Python や Java で普通に書くコード：先頭要素を覚えておき、列に追加してから表示する。
// 期待する診断：error[E0502]: cannot borrow `levels` as mutable because it is also borrowed as immutable
fn main() {
    let mut levels = vec![String::from("INFO"), String::from("WARN")];
    let first = &levels[0]; // 要素への共有借用
    levels.push(String::from("ERROR")); // push は再確保で要素を移動させ得るので、可変借用が要る
    println!("first={first}"); // first はまだ使われている
}
