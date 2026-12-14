fn main() {
    let packet = lecture13_reference::WorkPacket {
        issue: "LOCAL-SYNTHETIC-1",
        branch: "feature/issue-1-min-level",
        target: "develop",
        revision: "synthetic-A",
        verified_revision: "synthetic-A",
        tests: lecture13_reference::Check::Passed,
        local_act: lecture13_reference::Check::NotRun,
        audit: lecture13_reference::Audit::Accept,
        follow_up: None,
        documents: true,
        reviewed: true,
    };
    match lecture13_reference::evaluate_work(&packet) {
        Ok(()) => println!("synthetic packet accepted"),
        Err(blocked) => println!("blocked: {}", blocked.0.join(", ")),
    }
}
