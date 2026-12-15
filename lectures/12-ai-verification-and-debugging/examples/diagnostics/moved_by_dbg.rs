// 期待する診断: error[E0382]（borrow of moved value: `records`）
// dbg! は受け取った値を返すマクロで、値をそのまま渡すと所有権が dbg! に移る。
// 観察のために足した一行が、その後のコードを壊す。
// 直し方: dbg!(&records) と参照を渡す。観察が終わったら dbg! の行は消す。
fn main() {
    let records = vec!["INFO|a".to_string(), "ERROR|b".to_string()];
    dbg!(records);
    println!("{}", records.len());
}
