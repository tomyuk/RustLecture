// 関数の中で作った String への参照を返そうとする。寿命注釈を書いても通らない。
// 期待する診断：error[E0515]: cannot return reference to local variable `owned`
fn make_label<'a>(level: &'a str) -> &'a str {
    let owned = format!("[{level}]"); // owned はこの関数の終わりで破棄される
    &owned
}

fn main() {
    println!("{}", make_label("INFO"));
}
