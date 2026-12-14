//! 第5回 設計課題「複数ファイルと失敗の報告」の受け入れテスト。
//!
//! starter の `tests/` にコピーして使う（`cp ../design/acceptance.rs tests/design.rs`）。
//! 一時ディレクトリに入力を作り、バイナリをそこで起動して、標準出力・標準エラー・終了コードだけを確かめる。
//! エラーの型・関数のシグネチャ・module の分け方は自由に決めてよい。

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// テストごとに別の一時ディレクトリを作り、決まった三つの入力を置く。
fn workdir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("logsum-design05-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("ok.log"), "INFO|起動\nERROR|失敗\n").unwrap();
    fs::write(dir.join("second.log"), "WARN|注意\n").unwrap();
    fs::write(dir.join("bad.log"), "INFO|a\nこの行は壊れている\nERROR|b\n").unwrap();
    dir
}

fn logsum(test: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_logsum"))
        .args(args)
        .current_dir(workdir(test))
        .output()
        .expect("logsum を起動できること")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn all_files_succeed() {
    let output = logsum("all", &["ok.log", "second.log"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        text(&output.stdout),
        "ok.log: 受理2件・拒否0件\nsecond.log: 受理1件・拒否0件\n合計: 受理3件・拒否0件\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn missing_file_does_not_stop_others() {
    // 読めないファイルがあっても、残りのファイルは読む。合計は読めたファイルだけ。
    let output = logsum("missing", &["ok.log", "absent.log", "second.log"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stdout),
        "ok.log: 受理2件・拒否0件\nsecond.log: 受理1件・拒否0件\n合計: 受理3件・拒否0件\n"
    );
    let stderr = text(&output.stderr);
    assert_eq!(stderr.lines().count(), 1, "失敗一件につき一行: {stderr}");
    assert!(stderr.starts_with("logsum: absent.log: "), "{stderr}");
}

#[test]
fn bad_line_without_skip_reports_line_number() {
    let output = logsum("stop", &["bad.log", "ok.log"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stdout),
        "ok.log: 受理2件・拒否0件\n合計: 受理2件・拒否0件\n"
    );
    let stderr = text(&output.stderr);
    assert!(stderr.starts_with("logsum: bad.log: "), "{stderr}");
    assert!(stderr.contains("2行目"), "{stderr}");
}

#[test]
fn skip_counts_rejected_lines() {
    let output = logsum("skip", &["bad.log", "--skip"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        text(&output.stdout),
        "bad.log: 受理2件・拒否1件\n合計: 受理2件・拒否1件\n"
    );
}

#[test]
fn usage_errors_exit_2() {
    // 引数なしと、知らないオプションは使い方の誤り。ファイルは読まず、標準出力にも書かない。
    for args in [&[][..], &["ok.log", "--verbose"][..]] {
        let output = logsum("usage", args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}
