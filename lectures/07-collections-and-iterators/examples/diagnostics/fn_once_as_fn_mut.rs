// 期待する診断: error[E0525]（expected a closure that implements the `FnMut` trait,
// but this closure only implements `FnOnce`）
// クロージャの本体が、捕まえた report（String）を返して手放している。
// 一度呼ぶと report はもう手元にないので、このクロージャは一回しか呼べない（FnOnce）。
// 引数の位置に直接書いた場合は、FnMut として解釈されて E0507 になる。
// 直し方: report.clone() を返す、または呼び出し側を FnOnce を受け取る形にする。
fn call_twice<F: FnMut() -> String>(mut f: F) -> (String, String) {
    (f(), f())
}

fn main() {
    let report = String::from("INFO=1");
    // 先に変数へ束縛すると、クロージャの種類は本体だけから決まる（ここでは FnOnce）。
    let take = move || report;
    let pair = call_twice(take);
    println!("{pair:?}");
}
