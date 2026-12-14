//! 第12回のデバッグで見つけた不具合の回帰テスト。凍結契約（requirements.rs）とは別のファイルに置く。
//!
//! どちらも、契約のテストが失敗したあとに入力を小さくして得た最小の反例。
//! 契約のテストより入力が小さいので、失敗したときに原因の場所がすぐ分かる。

use logsum::gate::{Verdict, count_at_least, judge};
use logsum::parse::{Policy, parse_text};
use logsum::{Level, Record};

#[test]
fn error_counts_toward_warn_threshold() {
    // 不具合1：`==` で比べていたため、WARN を指定すると ERROR が数えられなかった。
    let records = [Record::new(Level::Error, "x")];
    assert_eq!(count_at_least(&records, Level::Warn), 1);
}

#[test]
fn rejected_line_is_not_an_error() {
    // 不具合2：読み飛ばした行を ERROR 相当として数えていた。最小の反例は「不正な行が1行だけ」。
    let parsed = parse_text("ERROR\n", Policy::Skip).unwrap();
    assert_eq!(parsed.rejected.len(), 1);
    assert_eq!(judge(&parsed, Some(Level::Error)), Verdict::Pass);
}
