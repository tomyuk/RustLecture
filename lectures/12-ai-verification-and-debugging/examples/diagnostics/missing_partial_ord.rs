// 期待する診断: error[E0369]（binary operation `>=` cannot be applied to type `Level`）
// 不具合（== で比べていた）を >= に直したら、今度はコンパイルできない。
// Level は PartialEq しか derive していないので、大小の比較を持たない。
// 直し方: #[derive(PartialEq, PartialOrd)] にする。順序は variant の宣言順（Info < Warn < Error）で決まる。
#[derive(Clone, Copy, PartialEq)]
enum Level {
    Info,
    Warn,
    Error,
}

fn count_at_least(levels: &[Level], minimum: Level) -> usize {
    levels.iter().filter(|level| **level >= minimum).count()
}

fn main() {
    let levels = [Level::Info, Level::Warn, Level::Error];
    println!("{}", count_at_least(&levels, Level::Warn));
}
