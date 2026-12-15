//! 第5節：引数位置と戻り値位置の impl Trait。
use logsum::model::*;
use logsum::summary::*;
use std::fmt::Display;

// 引数位置の impl Trait は、匿名の型引数の省略形。
// fn show<T: Display>(value: T) とほぼ同じ意味。
fn show(label: &str, value: impl Display) {
    println!("{label}: {value}");
}

// 戻り値位置の impl Trait は「具体的な型は一つだが、名前は公開しない」。
// 呼び出し元は Iterator<Item = &Record> として使えることだけを知る。
fn errors(records: &[Record]) -> impl Iterator<Item = &Record> {
    records.iter().filter(|r| r.is_error())
}

fn main() {
    let records = vec![
        Record::new(Level::Info, "起動"),
        Record::new(Level::Error, "失敗A"),
        Record::new(Level::Error, "失敗B"),
    ];
    show("件数", records.len()); // usize は Display を実装している
    show("形式", Summary::from_records(&records)); // &str も Display
    for record in errors(&records) {
        show("error", &record.message);
    }
}
