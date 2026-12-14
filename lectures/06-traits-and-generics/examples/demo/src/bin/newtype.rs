//! 第9節：孤児規則と newtype。Vec<Record> に Display を付けたいときの書き方。
use lecture06_demo::*;
use std::fmt;

// Display（標準）も Vec（標準）も外部のもの。直接 impl すると E0117 になる。
// 自分の型で包めば、その型は自分のクレートのものになる。
struct Report(Vec<Record>);

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for record in &self.0 {
            // {:?} は Level の Debug（derive したもの）を使う。
            writeln!(f, "[{:?}] {}", record.level, record.message)?;
        }
        Ok(())
    }
}

// Deref を実装すると Vec のメソッドをそのまま呼べるが、包んだ意味が薄れる。
// ここでは必要な操作だけを明示的に公開する。
impl Report {
    fn errors(&self) -> usize {
        self.0.iter().filter(|r| r.is_error()).count()
    }
}

fn main() {
    let report = Report(vec![
        Record::new(Level::Warn, "ディスク残量".into()),
        Record::new(Level::Error, "書き込み失敗".into()),
    ]);
    // Display を実装したので、to_string() と {} が使える。
    print!("{report}");
    println!("errors = {}", report.errors());
}
