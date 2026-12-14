use lecture07_reference::*;
fn main() {
    let records = vec![
        Record::new(Level::Warn, "注意".into()),
        Record::new(Level::Info, "起動".into()),
    ];
    let counts = count_iter(&records);
    for level in [Level::Info, Level::Warn, Level::Error] {
        println!("{level:?}={}", counts.get(&level).copied().unwrap_or(0));
    }
}
