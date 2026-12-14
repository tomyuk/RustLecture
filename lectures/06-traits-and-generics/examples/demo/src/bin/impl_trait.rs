//! 第5節：引数位置と戻り値位置の impl Trait。
use lecture06_demo::*;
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
        Record::new(Level::Info, "起動".into()),
        Record::new(Level::Error, "失敗A".into()),
        Record::new(Level::Error, "失敗B".into()),
    ];
    show("件数", records.len()); // usize は Display を実装している
    show("形式", summarize(&records).render().trim_end()); // &str も Display
    for record in errors(&records) {
        show("error", &record.message);
    }
}
