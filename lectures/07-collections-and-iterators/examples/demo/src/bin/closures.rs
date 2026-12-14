//! 第5〜6節：クロージャが外の変数をどう捕まえるかと、Fn / FnMut / FnOnce。
use lecture07_demo::*;

// 何度でも呼べて、捕まえた値を読むだけのクロージャを受け取る。
fn count_if<F: Fn(&Record) -> bool>(records: &[Record], pred: F) -> usize {
    records.iter().filter(|r| pred(r)).count()
}

// 呼ぶたびに捕まえた値を変更してよいクロージャを受け取る。mut f が必要。
fn for_each_record<F: FnMut(&Record)>(records: &[Record], mut f: F) {
    for r in records {
        f(r);
    }
}

// 一回だけ呼ぶ。捕まえた値を手放す（移動する）クロージャも受け取れる。
fn finish<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    let records = vec![
        Record::new(Level::Info, "起動".into()),
        Record::new(Level::Error, "失敗".into()),
        Record::new(Level::Warn, "注意".into()),
    ];

    // Fn：minimum を共有参照で捕まえる。
    let minimum = Level::Warn;
    println!("warn以上={}", count_if(&records, |r| r.level >= minimum));

    // FnMut：seen を可変参照で捕まえる。クロージャが生きている間、seen は直接触れない。
    let mut seen = Vec::new();
    for_each_record(&records, |r| seen.push(r.message.len()));
    println!("bytes={seen:?}");

    // FnOnce：report を move で所有し、本体で返して手放す。
    let report = format!("{} records", records.len());
    let take = move || report;
    println!("{}", finish(take));
    // println!("{report}"); // E0382：report はクロージャへ移動済み
}
