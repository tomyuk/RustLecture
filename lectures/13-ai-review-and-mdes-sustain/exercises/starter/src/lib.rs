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

#[allow(unused_variables)]
pub fn evaluate_work(packet: &WorkPacket<'_>) -> Result<(), Blocked> {
    todo!("実装課題: evaluate_work")
}
#[allow(unused_variables)]
pub fn evaluate_release(packet: &ReleasePacket<'_>) -> Result<(), Blocked> {
    todo!("実装課題: evaluate_release")
}
