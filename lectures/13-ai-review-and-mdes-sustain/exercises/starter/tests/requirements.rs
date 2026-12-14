use lecture13_starter::*;
fn work() -> WorkPacket<'static> {
    WorkPacket {
        issue: "LOCAL-SYNTHETIC-1",
        branch: "feature/issue-1-min-level",
        target: "develop",
        revision: "synthetic-A",
        verified_revision: "synthetic-A",
        tests: Check::Passed,
        local_act: Check::Passed,
        audit: Audit::Accept,
        follow_up: None,
        documents: true,
        reviewed: true,
    }
}
fn release() -> ReleasePacket<'static> {
    ReleasePacket {
        source: "develop",
        target: "main",
        revision: "synthetic-R",
        verified_revision: "synthetic-R",
        integrated: true,
        tests: Check::Passed,
        local_act: Check::Passed,
        full_audit: Audit::Accept,
        reviewed: true,
        release_note: true,
        migration_record: true,
        next_manifest: true,
    }
}
#[test]
fn accepted_work() {
    assert!(evaluate_work(&work()).is_ok());
}
#[test]
fn wrong_target() {
    let mut p = work();
    p.target = "main";
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn prototype_cannot_merge() {
    let mut p = work();
    p.branch = "prototype/issue-1-explore";
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn stale_evidence() {
    let mut p = work();
    p.verified_revision = "synthetic-old";
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn not_run_is_not_pass() {
    let mut p = work();
    p.local_act = Check::NotRun;
    assert!(evaluate_work(&p).is_err());
}
#[test]
fn follow_up_required() {
    let mut p = work();
    p.audit = Audit::FollowUp;
    assert!(evaluate_work(&p).is_err());
    p.follow_up = Some("FOLLOWUP-SYNTHETIC-2");
    assert!(evaluate_work(&p).is_ok());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn accepted_release() {
    assert!(evaluate_release(&release()).is_ok());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn direct_release_rejected() {
    let mut p = release();
    p.source = "feature/issue-1-min-level";
    assert!(evaluate_release(&p).is_err());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn release_stale_and_missing_docs() {
    let mut p = release();
    p.verified_revision = "old";
    p.release_note = false;
    assert!(evaluate_release(&p).is_err());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn release_requires_sustain() {
    let mut p = release();
    p.next_manifest = false;
    assert!(evaluate_release(&p).is_err());
}
