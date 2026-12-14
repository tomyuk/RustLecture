use lecture07_reference::*;

fn sample() -> Vec<Record> {
    vec![
        Record::new(Level::Info, "a".into()),
        Record::new(Level::Warn, "b".into()),
        Record::new(Level::Error, "秘密".into()),
    ]
}
#[test]
fn threshold() {
    let data = sample();
    assert_eq!(select(&data, Level::Warn).len(), 2);
    assert_eq!(data.len(), 3);
}
#[test]
fn empty_select() {
    assert!(select(&[], Level::Info).is_empty());
}
#[test]
fn include_equal() {
    let data = sample();
    assert_eq!(select(&data, Level::Error)[0].level, Level::Error);
}
#[test]
fn loop_counts() {
    assert_eq!(count_loop(&sample()).get(&Level::Info), Some(&1));
}
#[test]
fn equivalent() {
    assert_eq!(count_loop(&sample()), count_iter(&sample()));
}
#[test]
fn repeated_level() {
    let data = vec![Record::new(Level::Warn, "x".into()); 3];
    assert_eq!(count_iter(&data).get(&Level::Warn), Some(&3));
}
#[test]
fn redact_errors() {
    let mut data = sample();
    redact(&mut data);
    assert_eq!(data[2].message, "[redacted]");
    assert_eq!(data[0].message, "a");
}
#[test]
fn owned_messages() {
    assert_eq!(into_messages(sample()), ["a", "b", "秘密"]);
}
#[test]
fn empty_counts() {
    assert!(count_iter(&[]).is_empty());
}
#[test]
fn empty_transform() {
    let mut data = Vec::new();
    redact(&mut data);
    assert!(into_messages(data).is_empty());
}
