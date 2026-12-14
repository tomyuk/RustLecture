// 期待する診断: error[E0599]（no method named `len` found for enum `Result`）
// parse の戻り値は Result<Vec<u32>, ()>。Vec の len は、Result を開けてからでないと呼べない。
// 「失敗しうる」という情報を、型が呼び出し側に強制している。
// 直し方: parse()?.len()（呼び出し側も Result を返す）、または match で Err を扱う。
fn parse() -> Result<Vec<u32>, ()> {
    Ok(vec![])
}

fn main() {
    println!("{}", parse().len());
}
