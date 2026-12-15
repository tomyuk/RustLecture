// 期待する診断: error[E0063]（missing field `fail_on` in initializer of `Report`）
// 契約の改訂で構造体にフィールドを足すと、そのフィールドを書いていない既存の生成箇所がすべて止まる。
// レビューでは「改訂がどこまで波及するか」を、この診断の一覧で数えられる。
// 直し方: 既存の生成箇所に fail_on: None を書く。外部に公開する型なら、生成用の関数を用意して波及を抑える。
struct Report {
    files: usize,
    errors: usize,
    fail_on: Option<(&'static str, usize)>,
}

fn main() {
    let report = Report { files: 1, errors: 0 };
    println!("{} {} {:?}", report.files, report.errors, report.fail_on);
}
