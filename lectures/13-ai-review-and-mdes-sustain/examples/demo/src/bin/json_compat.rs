//! 第5節：契約の改訂が既存の利用者を壊さないことを、JSON の出力で確かめる。
//!
//! `--fail-on` を指定しないときの出力は第11回と同じで、指定したときだけ末尾に項目が増える。
use logsum::Summary;
use logsum::output::{Report, write_json};
use logsum::{Level, Record};

fn render(fail_on: Option<(Level, usize)>) -> String {
    let records = [
        Record::new(Level::Info, "a"),
        Record::new(Level::Error, "b"),
    ];
    let summary = Summary::from_records(&records);
    let report = Report {
        files: 1,
        summary: &summary,
        top: &[],
        fail_on,
    };
    let mut out = Vec::new();
    write_json(&mut out, &report).expect("Vec への書き込みは失敗しない");
    String::from_utf8(out).expect("UTF-8")
}

fn main() {
    let before = render(None);
    let after = render(Some((Level::Error, 1)));
    print!("{before}{after}");
    // 改訂前の形を「前置き」として含むか。末尾の } と改行を除いて比べる。
    let prefix = before.trim_end().trim_end_matches('}');
    println!("compatible prefix: {}", after.starts_with(prefix));
}
