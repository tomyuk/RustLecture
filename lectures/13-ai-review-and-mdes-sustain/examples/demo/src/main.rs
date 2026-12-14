fn main() {
    let packet = lecture13_demo::WorkPacket {
        issue: "LOCAL-SYNTHETIC-1",
        branch: "feature/issue-1-min-level",
        target: "develop",
        revision: "synthetic-A",
        verified_revision: "synthetic-A",
        tests: lecture13_demo::Check::Passed,
        local_act: lecture13_demo::Check::NotRun,
        audit: lecture13_demo::Audit::Accept,
        follow_up: None,
        documents: true,
        reviewed: true,
    };
    match lecture13_demo::evaluate_work(&packet) {
        Ok(()) => println!("synthetic packet accepted"),
        Err(blocked) => println!("blocked: {}", blocked.0.join(", ")),
    }
}
