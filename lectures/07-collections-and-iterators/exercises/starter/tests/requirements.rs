//! 第7回の要求。授業内6件、事後課題4件（`--ignored` で実行）。

use logsum::model::{Level, Record};
use logsum::parse::{Policy, parse_text};
use logsum::query::{at_least, count_by, redact, top_messages};

fn records() -> Vec<Record> {
    let text =
        "INFO|起動\nWARN|再試行\nERROR|接続失敗\nWARN|再試行\nERROR|接続失敗\nERROR|容量不足\n";
    parse_text(text, Policy::Stop).unwrap().records
}

#[test]
fn at_least_keeps_order() {
    let records = records();
    let levels: Vec<_> = at_least(&records, Level::Error)
        .map(|r| r.message.as_str())
        .collect();
    assert_eq!(levels, vec!["接続失敗", "接続失敗", "容量不足"]);
}

#[test]
fn at_least_info_returns_all() {
    let records = records();
    assert_eq!(at_least(&records, Level::Info).count(), records.len());
}

#[test]
fn count_by_level() {
    let counts = count_by(&records(), |r| r.level);
    assert_eq!(counts[&Level::Error], 3);
    assert_eq!(counts.get(&Level::Info), Some(&1));
}

#[test]
fn count_by_any_key() {
    let counts = count_by(&records(), |r| r.message.chars().count());
    assert_eq!(counts[&4], 3);
}

#[test]
fn top_messages_sorted_by_count_then_text() {
    let records = records();
    assert_eq!(
        top_messages(&records, 2),
        vec![("再試行", 2), ("接続失敗", 2)]
    );
}

#[test]
fn redact_in_place() {
    let mut records = records();
    assert_eq!(redact(&mut records, "接続"), 2);
    assert_eq!(records[2].message, "***失敗");
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn top_messages_with_large_n() {
    assert_eq!(top_messages(&records(), 10).len(), 4);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn top_messages_of_empty() {
    assert!(top_messages(&[], 3).is_empty());
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn redact_empty_word_changes_nothing() {
    let mut records = records();
    assert_eq!(redact(&mut records, ""), 0);
    assert_eq!(records, self::records());
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn at_least_is_lazy() {
    let records = records();
    let mut iter = at_least(&records, Level::Warn);
    assert_eq!(iter.next().map(|r| r.level), Some(Level::Warn));
}
