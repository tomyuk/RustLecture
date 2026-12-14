use lecture04_starter::*;

#[test]
fn pending_label() {
    assert_eq!(state_label(&JobState::Pending), "pending");
}
#[test]
fn running_label() {
    assert_eq!(state_label(&JobState::Running), "running");
}
#[test]
fn count_is_not_zero_sentinel() {
    assert_eq!(completed_count(&JobState::Pending), None);
    assert_eq!(completed_count(&JobState::Done { count: 0 }), Some(0));
}
#[test]
fn finish_empty() {
    assert_eq!(finish(&[]), JobState::Done { count: 0 });
}
#[test]
fn finish_records() {
    assert_eq!(
        finish(&[Record::new(Level::Info, "起動".into())]),
        JobState::Done { count: 1 }
    );
}
#[test]
fn done_label() {
    assert_eq!(state_label(&JobState::Done { count: 2 }), "done");
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn failed_label() {
    assert_eq!(
        state_label(&JobState::Failed {
            reason: "入力不正".into()
        }),
        "failed"
    );
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn failed_has_no_count() {
    assert_eq!(
        completed_count(&JobState::Failed { reason: "x".into() }),
        None
    );
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn failed_reason_preserved() {
    let state = JobState::Failed {
        reason: "再試行".into(),
    };
    if let JobState::Failed { reason } = state {
        assert_eq!(reason, "再試行")
    } else {
        panic!("wrong state")
    }
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn nonzero_count() {
    assert_eq!(completed_count(&JobState::Done { count: 7 }), Some(7));
}
