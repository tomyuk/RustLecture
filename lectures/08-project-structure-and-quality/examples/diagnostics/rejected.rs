// 期待する診断: error[E0603]（function `parse` is private）
// モジュールの中の項目は、既定では非公開（そのモジュールと子モジュールからだけ見える）。
// main は hidden の外にあるので、hidden::parse を呼べない。
// 直し方: pub fn parse にする。クレートの外へは出したくないなら pub(crate) fn parse。
mod hidden {
    fn parse() {}
}

fn main() {
    hidden::parse();
}
