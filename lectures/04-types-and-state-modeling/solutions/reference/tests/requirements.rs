//! 第4回の要求。授業内6件、事後課題4件（`--ignored` で実行）。

use logsum::line::LineView;
use logsum::model::{Level, Record, RunState, read_records};

#[test]
fn level_from_label_ignores_case() {
    assert_eq!(Level::from_label("warn"), Some(Level::Warn));
    assert_eq!(Level::from_label("ERROR"), Some(Level::Error));
    assert_eq!(Level::from_label("DEBUG"), None);
}

#[test]
fn level_order_follows_severity() {
    assert!(Level::Info < Level::Warn && Level::Warn < Level::Error);
}

#[test]
fn record_owns_message() {
    let record = {
        let line = String::from("INFO|起動");
        let view = LineView {
            level: &line[..4],
            message: &line[5..],
        };
        Record::from_view(&view).unwrap()
    };
    // line はブロックの終わりで捨てたが、record は自分の String を持っている。
    assert_eq!(record.message, "起動");
}

#[test]
fn record_rejects_unknown_level() {
    let view = LineView {
        level: "TRACE",
        message: "x",
    };
    assert_eq!(Record::from_view(&view), None);
}

#[test]
fn state_counts_accept_and_reject() {
    let state = RunState::Pending.accept().reject().accept().finish();
    assert_eq!(
        state,
        RunState::Finished {
            accepted: 2,
            rejected: 1
        }
    );
}

#[test]
fn read_records_skips_unknown_levels() {
    let (records, state) = read_records("INFO|a\nDEBUG|b\nERROR|c\n");
    assert_eq!(records.len(), 2);
    assert_eq!(state.label(), "finished");
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn empty_input_finishes_with_zero() {
    assert_eq!(
        RunState::Pending.finish(),
        RunState::Finished {
            accepted: 0,
            rejected: 0
        }
    );
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn failed_state_does_not_resume() {
    let state = RunState::Pending.fail(3, "壊れた行").accept().finish();
    assert_eq!(state.label(), "failed");
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn finished_state_ignores_later_events() {
    let done = RunState::Pending.accept().finish();
    assert_eq!(done.clone().reject(), done);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn labels_round_trip() {
    for level in [Level::Info, Level::Warn, Level::Error] {
        assert_eq!(Level::from_label(level.label()), Some(level));
    }
}
