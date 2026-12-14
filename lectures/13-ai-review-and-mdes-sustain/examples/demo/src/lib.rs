#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Passed,
    Failed,
    NotRun,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audit {
    Accept,
    FollowUp,
    RequestChanges,
    Reject,
}
#[derive(Debug)]
pub struct WorkPacket<'a> {
    pub issue: &'a str,
    pub branch: &'a str,
    pub target: &'a str,
    pub revision: &'a str,
    pub verified_revision: &'a str,
    pub tests: Check,
    pub local_act: Check,
    pub audit: Audit,
    pub follow_up: Option<&'a str>,
    pub documents: bool,
    pub reviewed: bool,
}
#[derive(Debug)]
pub struct ReleasePacket<'a> {
    pub source: &'a str,
    pub target: &'a str,
    pub revision: &'a str,
    pub verified_revision: &'a str,
    pub integrated: bool,
    pub tests: Check,
    pub local_act: Check,
    pub full_audit: Audit,
    pub reviewed: bool,
    pub release_note: bool,
    pub migration_record: bool,
    pub next_manifest: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Blocked(pub Vec<&'static str>);

fn check_audit(audit: Audit, follow_up: Option<&str>) -> bool {
    audit == Audit::Accept
        || (audit == Audit::FollowUp && follow_up.is_some_and(|id| !id.trim().is_empty()))
}
pub fn evaluate_work(p: &WorkPacket<'_>) -> Result<(), Blocked> {
    let mut reasons = Vec::new();
    if p.issue.trim().is_empty() {
        reasons.push("missing issue");
    }
    let allowed = [
        "feature/issue-",
        "fix/issue-",
        "docs/issue-",
        "refactor/issue-",
        "test/issue-",
        "ci/issue-",
        "audit/issue-",
        "hotfix/issue-",
    ];
    if !allowed
        .iter()
        .any(|prefix| p.branch.starts_with(prefix) && p.branch.len() > prefix.len())
    {
        reasons.push("not a dedicated implementation branch");
    }
    if p.target != "develop" {
        reasons.push("work PR must target develop");
    }
    if p.revision.is_empty() || p.revision != p.verified_revision {
        reasons.push("stale verification");
    }
    if p.tests != Check::Passed {
        reasons.push("tests not passed");
    }
    if p.local_act != Check::Passed {
        reasons.push("local act not passed");
    }
    if !check_audit(p.audit, p.follow_up) {
        reasons.push("audit unresolved");
    }
    if !p.documents {
        reasons.push("documents missing");
    }
    if !p.reviewed {
        reasons.push("review missing");
    }
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(Blocked(reasons))
    }
}
pub fn evaluate_release(p: &ReleasePacket<'_>) -> Result<(), Blocked> {
    let mut reasons = Vec::new();
    if p.source != "develop" || p.target != "main" {
        reasons.push("release must be develop to main");
    }
    if !p.integrated {
        reasons.push("work not integrated via PR");
    }
    if p.revision.is_empty() || p.revision != p.verified_revision {
        reasons.push("stale release verification");
    }
    if p.tests != Check::Passed || p.local_act != Check::Passed {
        reasons.push("release verification incomplete");
    }
    if p.full_audit != Audit::Accept {
        reasons.push("release audit not accepted by this teaching policy");
    }
    if !p.reviewed {
        reasons.push("release review missing");
    }
    if !p.release_note || !p.migration_record {
        reasons.push("release documents missing");
    }
    if !p.next_manifest {
        reasons.push("next manifest missing");
    }
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(Blocked(reasons))
    }
}
