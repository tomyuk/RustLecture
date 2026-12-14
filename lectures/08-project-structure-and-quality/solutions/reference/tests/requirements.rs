//! 第8回の要求：完成したバイナリを外から実行して確かめる統合テスト。
//! 授業内6件、事後課題4件（`--ignored` で実行）。

use std::path::Path;
use std::process::{Command, Output};

/// テスト対象のバイナリ。Cargo が統合テストのビルド時にパスを環境変数で渡す。
fn logsum(args: &[&str]) -> Output {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    Command::new(env!("CARGO_BIN_EXE_logsum"))
        .args(args)
        .current_dir(fixtures)
        .output()
        .expect("logsum を起動できること")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn text_report() {
    let output = logsum(&["app.log"]);
    assert!(output.status.success());
    assert_eq!(
        stdout(&output),
        "files=1 INFO=1 WARN=2 ERROR=3 rejected=0\n   2 再試行します\n   2 接続できません\n   1 容量が不足しています\n"
    );
}

#[test]
fn top_and_min_level() {
    let output = logsum(&["app.log", "--top", "1", "--min-level", "error"]);
    assert_eq!(
        stdout(&output),
        "files=1 INFO=1 WARN=2 ERROR=3 rejected=0\n   2 接続できません\n"
    );
}

#[test]
fn json_report() {
    let output = logsum(&["app.log", "--top", "1", "--format", "json"]);
    assert_eq!(
        stdout(&output),
        "{\"files\":1,\"info\":1,\"warn\":2,\"error\":3,\"rejected\":0,\"top\":[{\"message\":\"再試行します\",\"count\":2}]}\n"
    );
}

#[test]
fn broken_line_stops_with_exit_1() {
    let output = logsum(&["broken.log"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("2行目"));
}

#[test]
fn skip_continues() {
    let output = logsum(&["broken.log", "--skip", "--top", "0"]);
    assert_eq!(
        stdout(&output),
        "files=1 INFO=1 WARN=0 ERROR=1 rejected=1\n"
    );
}

#[test]
fn usage_error_exit_2() {
    let output = logsum(&[]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn multiple_files_are_merged() {
    let output = logsum(&["app.log", "broken.log", "--skip", "--top", "0"]);
    assert_eq!(
        stdout(&output),
        "files=2 INFO=2 WARN=2 ERROR=4 rejected=1\n"
    );
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn missing_file_names_path() {
    let output = logsum(&["absent.log"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("absent.log"));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn unknown_format_is_usage_error() {
    assert_eq!(
        logsum(&["app.log", "--format", "xml"]).status.code(),
        Some(2)
    );
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn version_flag() {
    let output = logsum(&["--version"]);
    assert!(stdout(&output).starts_with("logsum 0.8"));
}
