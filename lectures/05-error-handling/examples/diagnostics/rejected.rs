// 期待する診断: error[E0277]（the `?` operator can only be used in a function that returns `Result` or `Option`）
// bad の戻り値は u32。? は Err を見つけると「関数から Err を返す」ので、
// 戻り値が Result でない関数では使えない。
// 直し方: fn bad() -> Result<u32, std::num::ParseIntError> にする。
// 失敗がありえないと証明できるなら expect に理由を書く。
fn parse() -> Result<u32, std::num::ParseIntError> {
    "x".parse()
}

fn bad() -> u32 {
    parse()?
}

fn main() {
    let _ = bad();
}
