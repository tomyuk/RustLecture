//! 第8節：自分の型に Iterator を実装する。next を一つ書けば、全アダプタが使える。
use lecture07_demo::*;

/// "LEVEL|message" の行を一つずつ Record にして返す。入力の &str を借用したまま進む。
struct Records<'a> {
    lines: std::str::Lines<'a>,
}

impl<'a> Records<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            lines: text.lines(),
        }
    }
}

impl Iterator for Records<'_> {
    type Item = Record;

    fn next(&mut self) -> Option<Record> {
        // 解析できない行は飛ばす（この例の方針）。行が尽きたら None。
        for line in self.lines.by_ref() {
            let Some((level, message)) = line.split_once('|') else {
                continue;
            };
            let level = match level {
                "INFO" => Level::Info,
                "WARN" => Level::Warn,
                "ERROR" => Level::Error,
                _ => continue,
            };
            return Some(Record::new(level, message.to_string()));
        }
        None
    }
}

// 戻り値位置の impl Iterator：具体的な型（Filter<Records, ...>）を公開しない。
fn errors(text: &str) -> impl Iterator<Item = Record> + '_ {
    Records::new(text).filter(Record::is_error)
}

fn main() {
    let text = "INFO|起動\nBAD\nERROR|接続\nWARN|注意\nERROR|再試行";
    // next しか書いていないのに、count・map・take などが使える（Iterator の既定の実装）。
    println!("records={}", Records::new(text).count());
    let first_two: Vec<String> = Records::new(text).map(|r| r.message).take(2).collect();
    println!("{first_two:?}");
    for r in errors(text) {
        println!("error: {}", r.message);
    }
}
