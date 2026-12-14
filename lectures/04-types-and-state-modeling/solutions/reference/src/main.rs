use lecture04_reference::*;
fn main() {
    let records = vec![Record::new(Level::Info, "起動".into())];
    let state = finish(&records);
    println!(
        "state={} count={:?}",
        state_label(&state),
        completed_count(&state)
    );
}
