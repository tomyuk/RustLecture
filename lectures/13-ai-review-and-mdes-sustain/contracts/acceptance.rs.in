//! `--fail-on` の受け入れ契約（第11回で凍結、第13回で改訂）。授業内6件、事後課題4件（`--ignored` で実行）。
//!
//! 改訂の内容と理由は `contracts/frozen.json` と ADR に記録する。
//!
//! このファイルは `contracts/acceptance.rs.in` と同一でなければならない。実装の都合で書き換えず、
//! 追加のテストは別のファイル（たとえば `tests/mine.rs`）に書く。
//! すべてバイナリを外から起動して確かめるので、内部の関数名や型の設計は自由に決めてよい。

use std::path::Path;
use std::process::{Command, Output};

/// `tests/fixtures` で logsum を起動する。
fn logsum(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_logsum"))
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))
        .output()
        .expect("logsum を起動できること")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn without_fail_on_errors_still_exit_0() {
    // 既存の契約：ERROR があっても、--fail-on を付けなければ終了コードは0のまま。
    let output = logsum(&["app.log"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
}

#[test]
fn fail_on_error_exits_3_after_full_report() {
    let plain = logsum(&["app.log"]);
    let output = logsum(&["app.log", "--fail-on", "error"]);
    assert_eq!(output.status.code(), Some(3));
    // 判定は出力の後。標準出力は --fail-on なしとまったく同じ。
    assert_eq!(stdout(&output), stdout(&plain));
    // 理由は標準エラーに一行。レベルと件数を含める。
    let message = stderr(&output);
    assert_eq!(message.lines().count(), 1, "{message}");
    assert!(
        message.contains("ERROR") && message.contains('3'),
        "{message}"
    );
}

#[test]
fn higher_levels_also_count() {
    // --fail-on warn は「WARN 以上」。app.log の ERROR 3件と WARN 2件で5件。
    let output = logsum(&["app.log", "--fail-on", "warn"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(stderr(&output).contains('5'), "{}", stderr(&output));
}

#[test]
fn parse_failure_wins_over_fail_on() {
    // 読み込みの失敗（1）は判定（3）より優先する。部分的な結果は出力しない。
    let output = logsum(&["broken.log", "--fail-on", "info"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn unknown_level_is_usage_error() {
    let output = logsum(&["app.log", "--fail-on", "debug"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn json_reports_fail_on_only_when_given() {
    // 第13回の改訂：--fail-on を指定したときだけ JSON の末尾に "fail_on" を足す。指定しなければ従来どおり。
    let plain = stdout(&logsum(&["app.log", "--format", "json"]));
    assert!(!plain.contains("fail_on"));
    let output = logsum(&["app.log", "--format", "json", "--fail-on", "error"]);
    assert_eq!(output.status.code(), Some(3));
    let expected = plain.trim_end().trim_end_matches('}').to_string()
        + r#","fail_on":{"level":"ERROR","count":3}}"#
        + "\n";
    assert_eq!(stdout(&output), expected);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn threshold_not_reached_exits_0() {
    // second.log は INFO と WARN だけ。
    let output = logsum(&["second.log", "--fail-on", "error"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn skipped_lines_never_count() {
    // junk.log の2・3行目は本文に ERROR と書いてあるが、不正な行として読み飛ばされる。
    // レベルが確定していない行は数えない。
    let output = logsum(&["junk.log", "--skip", "--fail-on", "error"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).contains("rejected=2"));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn any_file_can_trigger() {
    // 判定は全ファイルを合算した結果に対して行う。
    let output = logsum(&["second.log", "app.log", "--fail-on", "error"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(stdout(&output).starts_with("files=2 "));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn every_load_path_agrees() {
    // 読み込みの経路（順次・scope・rayon・非同期）によって判定が変わらない。
    let expected = logsum(&["app.log", "second.log", "--fail-on", "error"]);
    for extra in [
        &["--mode", "scoped"][..],
        &["--mode", "rayon"][..],
        &["--timeout-ms", "5000"][..],
    ] {
        let mut args = vec!["app.log", "second.log", "--fail-on", "error"];
        args.extend_from_slice(extra);
        let output = logsum(&args);
        assert_eq!(output.status.code(), Some(3), "{extra:?}");
        assert_eq!(stdout(&output), stdout(&expected), "{extra:?}");
    }
}
