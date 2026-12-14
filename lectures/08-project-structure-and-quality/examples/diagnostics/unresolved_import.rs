// 期待する診断: error[E0432]（unresolved import `crate::parsr`）
// use のパスは、モジュールの木をたどった実在の名前でなければならない。綴りの誤りもここで見つかる。
// ファイルに分けた場合は、lib.rs の mod parser; を書き忘れても同じエラーになる。
// 直し方: use crate::parser::parse_level; と正しい名前にする。
mod parser {
    pub fn parse_level(text: &str) -> Option<u8> {
        match text {
            "INFO" => Some(0),
            "ERROR" => Some(2),
            _ => None,
        }
    }
}

use crate::parsr::parse_level;

fn main() {
    println!("{:?}", parse_level("INFO"));
}
