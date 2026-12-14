use lecture03_starter::*;

#[test]
fn ascii() {
    assert_eq!(split_record("INFO|boot"), Some(("INFO", "boot")));
}
#[test]
fn japanese() {
    assert_eq!(split_record("WARN|再試行"), Some(("WARN", "再試行")));
}
#[test]
fn missing() {
    assert_eq!(split_record("INFO"), None);
}
#[test]
fn empty_fields() {
    assert_eq!(split_record("|x"), None);
    assert_eq!(split_record("INFO|"), None);
}
#[test]
fn extra_delimiter() {
    assert_eq!(split_record("INFO|a|b"), Some(("INFO", "a|b")));
}
#[test]
fn in_place() {
    let mut s = String::from("記録");
    mark_in_place(&mut s);
    assert_eq!(s, "記録 [checked]");
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn longer_left() {
    assert_eq!(longer("long", "x"), "long");
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn longer_right() {
    assert_eq!(longer("x", "long"), "long");
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn tie() {
    assert_eq!(longer("aa", "bb"), "aa");
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn longer_empty() {
    assert_eq!(longer("", ""), "");
}
