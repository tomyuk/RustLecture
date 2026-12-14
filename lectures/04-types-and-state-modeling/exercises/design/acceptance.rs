//! 第4回 設計課題「DEBUG レベルと拒否の上限」の受け入れテスト。
//!
//! starter の `tests/` にコピーして使う（`cp ../design/acceptance.rs tests/design.rs`）。
//! バイナリを外から起動し、標準入力にログを渡して、標準出力と終了コードだけを確かめる。
//! 型の名前・variant の分け方・関数のシグネチャは自由に決めてよい。

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// 引数なしで logsum を起動し、`input` を標準入力に書いて、終了まで待つ。
fn logsum_with_stdin(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_logsum"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("logsum を起動できること");
    // 書き終えたら stdin を drop して閉じる。閉じないと logsum は入力の終わりを待ち続ける。
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn debug_level_is_accepted() {
    let output = logsum_with_stdin("INFO|起動\nDEBUG|詳細\n");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        "INFO: 起動\nDEBUG: 詳細\n状態: 完了（受理2件・拒否0件）\n"
    );
}

#[test]
fn level_label_ignores_case() {
    let output = logsum_with_stdin("debug|小文字\nWarn|混在\n");
    assert_eq!(
        stdout(&output),
        "DEBUG: 小文字\nWARN: 混在\n状態: 完了（受理2件・拒否0件）\n"
    );
}

#[test]
fn up_to_three_rejections_still_finish() {
    // 不正な行が3行まではそのまま読み続ける。コメントと空行は数えない。
    let output = logsum_with_stdin("# 見出し\nx\n\nTRACE|未対応\ny\nERROR|失敗\n");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        "ERROR: 失敗\n状態: 完了（受理1件・拒否3件）\n"
    );
}

#[test]
fn fourth_rejection_aborts() {
    // 4件目の拒否（6行目）で打ち切る。7行目の INFO|c は読まない。行番号は入力の物理行（1始まり）。
    let output = logsum_with_stdin("INFO|a\nx\ny\nINFO|b\nz\nw\nINFO|c\n");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "INFO: a\nINFO: b\n状態: 中断（6行目で拒否が3件を超えました）\n"
    );
}

#[test]
fn empty_input_finishes_with_zero() {
    let output = logsum_with_stdin("");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "状態: 完了（受理0件・拒否0件）\n");
}
