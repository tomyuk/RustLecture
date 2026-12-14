//! 第8節：不正な行を見つけたとき、止めるか、集めて続けるか。
use lecture05_demo::*;

/// 方針A：最初の不正で止める（配布コードの parse_text と同じ）。
fn strict(text: &str) -> Result<Vec<Record>, ParseError> {
    parse_text(text)
}

/// 方針B：正しい行は使い、不正な行は全部集めて報告する。
fn lenient(text: &str) -> (Vec<Record>, Vec<ParseError>) {
    let mut records = Vec::new();
    let mut errors = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line, i + 1) {
            Ok(record) => records.push(record),
            Err(error) => errors.push(error),
        }
    }
    (records, errors)
}

fn main() {
    let text = "INFO|起動\nBAD|x\nWARN|注意\nERROR\nERROR|停止";

    match strict(text) {
        Ok(records) => println!("strict: {} records", records.len()),
        Err(e) => println!("strict: 停止 ({e})"),
    }

    let (records, errors) = lenient(text);
    println!(
        "lenient: {} records, {} errors",
        records.len(),
        errors.len()
    );
    for e in &errors {
        println!("  {e}");
    }

    // 方針Bは Iterator::partition でも書ける。
    let (ok, bad): (Vec<_>, Vec<_>) = text
        .lines()
        .enumerate()
        .map(|(i, l)| parse_line(l, i + 1))
        .partition(Result::is_ok);
    println!("partition: {} ok, {} bad", ok.len(), bad.len());
}
