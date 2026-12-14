// 期待する診断: error[E0382]（borrow of moved value: `values`）
// into_iter() は Vec を消費する（self を値で受け取る）。呼んだ後の values は使えない。
// 直し方: 読むだけなら values.iter()（&String が流れる）にする。
// 所有値が必要で元も残したいなら、values.iter().cloned() と明示的に複製する。
fn main() {
    let values = vec![String::from("a")];
    let out: Vec<_> = values.into_iter().collect();
    println!("{} {}", values.len(), out.len());
}
