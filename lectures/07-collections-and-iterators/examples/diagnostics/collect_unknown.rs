// 期待する診断: error[E0283]（type annotations needed）
// collect は FromIterator を実装したどの型にでも集められる（Vec、HashSet、String…）。
// 集める先の型がどこにも書かれていないので、コンパイラが決められない。
// 直し方: let levels: Vec<_> = ... と書くか、collect::<Vec<_>>() とする。
fn main() {
    let lines = ["INFO|a", "WARN|b"];
    let levels = lines.iter().map(|l| l.split('|').next()).collect();
    println!("{levels:?}");
}
