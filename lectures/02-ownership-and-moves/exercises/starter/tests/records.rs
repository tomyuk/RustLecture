use lecture02_starter::{keep_and_mark, mark_and_measure, mark_record};

#[test]
fn marker_for_ascii() {
    assert_eq!(
        mark_record(String::from("INFO boot")),
        "INFO boot [checked]"
    );
}
#[test]
fn marker_for_empty() {
    assert_eq!(mark_record(String::new()), " [checked]");
}
#[test]
fn marker_preserves_japanese() {
    assert_eq!(mark_record(String::from("記録")), "記録 [checked]");
}
#[test]
fn measure_ascii_before_marking() {
    assert_eq!(
        mark_and_measure(String::from("INFO")),
        (String::from("INFO [checked]"), 4)
    );
}
#[test]
fn measure_empty_before_marking() {
    assert_eq!(
        mark_and_measure(String::new()),
        (String::from(" [checked]"), 0)
    );
}
#[test]
fn measure_utf8_bytes_not_characters() {
    assert_eq!(
        mark_and_measure(String::from("記録")),
        (String::from("記録 [checked]"), 6)
    );
}

#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn keep_original_ascii() {
    assert_eq!(
        keep_and_mark(String::from("INFO")),
        (String::from("INFO"), String::from("INFO [checked]"))
    );
}
#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn keep_original_empty() {
    assert_eq!(
        keep_and_mark(String::new()),
        (String::new(), String::from(" [checked]"))
    );
}
#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn keep_original_japanese() {
    assert_eq!(
        keep_and_mark(String::from("記録")),
        (String::from("記録"), String::from("記録 [checked]"))
    );
}
#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn returned_strings_are_independent() {
    let (mut original, mut marked) = keep_and_mark(String::from("INFO"));
    original.push_str(" original-only");
    marked.push_str(" marked-only");
    assert_eq!(original, "INFO original-only");
    assert_eq!(marked, "INFO [checked] marked-only");
}
