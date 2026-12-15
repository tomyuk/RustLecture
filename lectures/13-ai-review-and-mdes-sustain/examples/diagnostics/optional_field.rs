// 期待する診断: error[E0308]（mismatched types: expected `Option<(&str, usize)>`, found `(_, _)`）
// fail_on は --fail-on を指定したときだけある項目なので Option。タプルとして直接分解することはできない。
// 「ないとき」の扱いを書かずに済ませることを、型が許さない。
// 直し方: if let Some((level, count)) = report.fail_on { ... } と書き、None のときは JSON に項目を出さない。
struct Report {
    fail_on: Option<(&'static str, usize)>,
}

fn main() {
    let report = Report { fail_on: Some(("ERROR", 2)) };
    let (level, count) = report.fail_on;
    println!("{level} {count}");
}
