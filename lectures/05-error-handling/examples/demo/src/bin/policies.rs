//! 第9節：不正な行を見つけたとき、止めるか、集めて続けるか。
//! logsum の `parse_text` は、二つの方針を `Policy` で選べるようにしている。
use logsum::parse::{Policy, parse_line, parse_text};

fn main() {
    let text = "INFO|起動\nBAD|x\nWARN|注意\nERROR\nERROR|停止";

    // 方針A：最初の不正で止める。
    match parse_text(text, Policy::Stop) {
        Ok(parsed) => println!("Stop: {} records", parsed.records.len()),
        Err(e) => println!("Stop: 停止 ({e})"),
    }

    // 方針B：正しい行は使い、不正な行は全部集めて報告する。Err は返らない。
    let parsed = parse_text(text, Policy::Skip).expect("Skip は失敗しない");
    println!(
        "Skip: {} records, {} errors",
        parsed.records.len(),
        parsed.rejected.len()
    );
    for e in &parsed.rejected {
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
