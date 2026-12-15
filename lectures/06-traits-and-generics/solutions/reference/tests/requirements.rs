//! 第6回の要求。授業内6件、事後課題4件（`--ignored` で実行）。

use std::io;

use logsum::parse::{Policy, parse_text};
use logsum::sink::{MemorySink, SummarySink, WriterSink, publish, publish_dyn};
use logsum::summary::Summary;

fn sample() -> Summary {
    let parsed = parse_text("INFO|a\nWARN|b\nERROR|c\nERROR|d\nbroken\n", Policy::Skip).unwrap();
    Summary::from_parsed(&parsed)
}

#[test]
fn summary_counts_levels() {
    let summary = sample();
    assert_eq!((summary.info, summary.warn, summary.error), (1, 1, 2));
    assert_eq!(summary.rejected, 1);
}

#[test]
fn summary_display() {
    assert_eq!(sample().to_string(), "INFO=1 WARN=1 ERROR=2 rejected=1");
}

#[test]
fn memory_sink_records_publish() {
    let mut sink = MemorySink::default();
    // MemorySink の Error は Infallible なので、この let は else なしで書ける。
    let Ok(()) = publish(&sample(), &mut sink);
    assert_eq!(sink.written, vec![sample()]);
}

#[test]
fn text_sink_writes_one_line() {
    let mut sink = WriterSink(Vec::new());
    publish(&sample(), &mut sink).unwrap();
    assert_eq!(
        String::from_utf8(sink.0).unwrap(),
        "INFO=1 WARN=1 ERROR=2 rejected=1\n"
    );
}

#[test]
fn empty_summary_is_still_published() {
    let mut sink = MemorySink::default();
    let Ok(()) = publish(&Summary::default(), &mut sink);
    assert_eq!(sink.written.len(), 1);
}

#[test]
fn total_counts_accepted_only() {
    assert_eq!(sample().total(), 4);
}

/// 書き込みに必ず失敗する出力先。エラーが呼び出し元へ届くかを確かめる。
struct BrokenSink;

impl SummarySink for BrokenSink {
    type Error = io::Error;
    fn emit(&mut self, _: &Summary) -> io::Result<()> {
        Err(io::Error::other("disk full"))
    }
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn sink_errors_reach_caller() {
    assert_eq!(
        publish(&sample(), &mut BrokenSink).unwrap_err().to_string(),
        "disk full"
    );
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn dyn_sink_selected_at_runtime() {
    let mut text = WriterSink(Vec::new());
    let sinks: [&mut dyn SummarySink<Error = io::Error>; 1] = [&mut text];
    for sink in sinks {
        publish_dyn(&sample(), sink).unwrap();
    }
    assert!(!text.0.is_empty());
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn dyn_sink_propagates_error() {
    assert!(publish_dyn(&sample(), &mut BrokenSink).is_err());
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn default_summary_is_zero() {
    assert_eq!(
        Summary::default().to_string(),
        "INFO=0 WARN=0 ERROR=0 rejected=0"
    );
}
