use lecture01_starter::{summarize, summarize_nonnegative};

#[test]
fn empty_input() {
    assert_eq!(summarize(&[]), (0, 0, None));
}
#[test]
fn one_value() {
    assert_eq!(summarize(&[8]), (1, 8, Some(8)));
}
#[test]
fn mixed_signs() {
    assert_eq!(summarize(&[5, -2, 8]), (3, 11, Some(8)));
}
#[test]
fn negative_only() {
    assert_eq!(summarize(&[-5, -2]), (2, -7, Some(-2)));
}
#[test]
fn zero_is_a_value() {
    assert_eq!(summarize(&[0]), (1, 0, Some(0)));
}
#[test]
fn sum_uses_i64() {
    assert_eq!(
        summarize(&[i32::MAX, i32::MAX]),
        (2, 4_294_967_294, Some(i32::MAX))
    );
}

#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn nonnegative_filters_every_summary_field() {
    assert_eq!(summarize_nonnegative(&[-3, 0, 5, -1]), (2, 5, Some(5)));
}
#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn all_filtered_means_no_maximum() {
    assert_eq!(summarize_nonnegative(&[-3, -1]), (0, 0, None));
}
#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn empty_nonnegative_input() {
    assert_eq!(summarize_nonnegative(&[]), (0, 0, None));
}
#[test]
#[ignore = "事後課題: --ignoredで実行する"]
fn nonnegative_keeps_zero() {
    assert_eq!(summarize_nonnegative(&[0, -1]), (1, 0, Some(0)));
}
