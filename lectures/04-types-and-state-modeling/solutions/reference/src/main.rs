use lecture04_reference::*;

fn main() {
    let records = vec![Record::new(Level::Info, "起動".into())];
    // finish は &[Record] を借りる。&records（&Vec<Record>）は自動で &[Record] になる。
    let state = finish(&records);
    // completed_count は Option<usize>。{:?} で Some(1) と表示される。
    println!(
        "state={} count={:?}",
        state_label(&state),
        completed_count(&state)
    );
}
