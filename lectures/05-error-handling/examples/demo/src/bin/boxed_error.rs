//! 第10節：Box<dyn Error> で種類の違う失敗をまとめ、必要なら downcast_ref で取り出す。
use logsum::error::*;
use logsum::parse::*;
use std::error::Error;

// 失敗の型を一つに決めず、「Error を実装した何か」として返す。
// アプリケーションの最上位（main の近く）で使うと書き方が短くなる。
fn first_count(text: &str) -> Result<u32, Box<dyn Error>> {
    let parsed = parse_text(text, Policy::Stop)?; // ParseError → Box<dyn Error>
    let first = parsed.records.first().ok_or("空の入力")?; // &str → Box<dyn Error>
    let n: u32 = first.message.trim().parse()?; // ParseIntError → Box<dyn Error>
    Ok(n)
}

fn main() {
    for text in ["INFO|42", "INFO|abc", "BAD|1", ""] {
        match first_count(text) {
            Ok(n) => println!("{text:?}: {n}"),
            Err(e) => {
                // 型の情報は消えているが、downcast_ref で「ParseError だったか」は調べられる。
                let kind = if e.downcast_ref::<ParseError>().is_some() {
                    "ParseError"
                } else if e.downcast_ref::<std::num::ParseIntError>().is_some() {
                    "ParseIntError"
                } else {
                    "other"
                };
                println!("{text:?}: {kind}: {e}");
            }
        }
    }
}
