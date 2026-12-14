// 予測してから実行する：この行の組み合わせはコンパイルできるか。
// 期待する診断：error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
fn main() {
    let mut s = String::from("INFO");
    let view = &s; // 共有借用の開始
    s.push_str("!"); // ここで可変借用が必要になる。view はまだ後で使われる
    println!("{view}"); // view の最後の使用。借用はここまで続いている
}
