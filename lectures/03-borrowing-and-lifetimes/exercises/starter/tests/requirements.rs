//! 第3回の要求。授業内6件、事後課題4件（`--ignored` で実行）。

use logsum::line::{LineView, content_lines, longest_message, normalize_level, split_line};

#[test]
fn split_ascii() {
    let view = split_line("INFO|boot").unwrap();
    assert_eq!((view.level, view.message), ("INFO", "boot"));
}

#[test]
fn split_japanese_and_trim() {
    let view = split_line(" WARN | 再試行 ").unwrap();
    assert_eq!((view.level, view.message), ("WARN", "再試行"));
}

#[test]
fn split_rejects_missing_or_empty() {
    assert_eq!(split_line("INFO"), None);
    assert_eq!(split_line("|x"), None);
    assert_eq!(split_line("INFO|  "), None);
}

#[test]
fn split_keeps_later_separators() {
    assert_eq!(split_line("INFO|a|b").unwrap().message, "a|b");
}

#[test]
fn split_borrows_from_input() {
    let line = String::from("ERROR|disk");
    let view = split_line(&line).unwrap();
    // 返された参照が入力の範囲内を指している（複製していない）ことを確かめる。
    let range = line.as_bytes().as_ptr_range();
    assert!(range.contains(&view.message.as_ptr()));
}

#[test]
fn content_lines_skip_blank_and_comments() {
    let text = "# note\nINFO|a\n\n  \nWARN|b\n";
    assert_eq!(content_lines(text), vec!["INFO|a", "WARN|b"]);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn longest_prefers_first_on_tie() {
    let views = [
        LineView {
            level: "INFO",
            message: "ab",
        },
        LineView {
            level: "WARN",
            message: "cd",
        },
    ];
    assert_eq!(longest_message(&views), Some("ab"));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn longest_outlives_views() {
    let text = String::from("INFO|short\nWARN|much longer");
    let found = {
        let views: Vec<_> = content_lines(&text)
            .into_iter()
            .filter_map(split_line)
            .collect();
        longest_message(&views)
    };
    // views はブロックの終わりで捨てたが、結果は text を指しているので使える。
    assert_eq!(found, Some("much longer"));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn longest_of_empty() {
    assert_eq!(longest_message(&[]), None);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn normalize_in_place() {
    let mut level = String::from(" warn ");
    normalize_level(&mut level);
    assert_eq!(level, "WARN");
}
