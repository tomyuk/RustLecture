//! 第9回 設計課題「--jobs N」の受け入れテスト。
//!
//! starter の `tests/` にコピーして使う（`cp ../design/acceptance.rs tests/design.rs`）。
//! バイナリを外から起動して振る舞いだけを確かめるので、関数名・型・module の分け方は自由に決めてよい。

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn logsum(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_logsum"))
        .args(args)
        .current_dir(fixtures())
        .output()
        .expect("logsum を起動できること")
}

/// `--jobs` を付けない順次版の出力。各テストの期待値にする。
fn sequential(files: &[&str]) -> String {
    let mut args = files.to_vec();
    args.extend(["--skip", "--mode", "sequential"]);
    let output = logsum(&args);
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn scoped_with_one_job_matches_sequential() {
    let files = ["app.log", "second.log", "broken.log"];
    let mut args = files.to_vec();
    args.extend(["--skip", "--mode", "scoped", "--jobs", "1"]);
    let output = logsum(&args);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        sequential(&files)
    );
}

#[test]
fn rayon_with_two_jobs_matches_sequential() {
    let files = ["app.log", "second.log", "broken.log"];
    let mut args = files.to_vec();
    args.extend(["--skip", "--mode", "rayon", "--jobs", "2"]);
    let output = logsum(&args);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        sequential(&files)
    );
}

#[test]
fn many_files_with_few_jobs() {
    // 50 ファイルを 3 本で読む。ファイル数より上限が小さくても、全件を入力順に処理する。
    let files = vec!["second.log"; 50];
    let mut args = files.clone();
    args.extend(["--skip", "--mode", "scoped", "--jobs", "3"]);
    let output = logsum(&args);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        sequential(&files)
    );
}

#[test]
fn zero_jobs_is_usage_error() {
    // 1 本なら受け付ける（--jobs を知らない実装の「知らない引数」による 2 と区別するため）。
    assert!(
        logsum(&["app.log", "--mode", "scoped", "--jobs", "1"])
            .status
            .success()
    );
    // 0 本では何も処理できない。実行時の失敗（1）ではなく、使い方の誤り（2）として断る。
    let output = logsum(&["app.log", "--mode", "scoped", "--jobs", "0"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn failure_is_reported_in_input_order() {
    // 2 番目（存在しない）と 3 番目（不正な行）が失敗する。上限があっても、先に並ぶ失敗を報告する。
    let output = logsum(&[
        "app.log",
        "absent.log",
        "broken.log",
        "--mode",
        "scoped",
        "--jobs",
        "2",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("absent.log"));
}
