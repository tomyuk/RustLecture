// 期待する診断: error[E0117]（孤児規則：外部の trait を外部の型に実装した）
// Display も Vec<String> も標準ライブラリのもの。どちらも自分のクレートで定義していない。
// 直し方: struct Lines(Vec<String>); という newtype を作り、そちらに Display を実装する。
use std::fmt;

impl fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.join("\n"))
    }
}

fn main() {}
