//! 第6回 設計課題「出力形式と出力先を増やす」の受け入れテスト。
//!
//! starter の `tests/` にコピーして使う（`cp ../design/acceptance.rs tests/design.rs`）。
//! 一時ディレクトリに入力を作り、バイナリをそこで起動して、標準出力・標準エラー・終了コードと、
//! `--out` で書かれたファイルの中身だけを確かめる。trait と型の設計は自由に決めてよい。

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn workdir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("logsum-design06-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("app.log"),
        "INFO|起動\nこの行は壊れている\nERROR|失敗\nERROR|再失敗\n",
    )
    .unwrap();
    dir
}

fn logsum(dir: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_logsum"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("logsum を起動できること")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

const TEXT: &str = "INFO=1 WARN=0 ERROR=2 rejected=1\n";
const KV: &str = "info=1\nwarn=0\nerror=2\nrejected=1\n";

#[test]
fn text_is_the_default() {
    let dir = workdir("default");
    let output = logsum(&dir, &["app.log", "--skip"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text(&output.stdout), TEXT);
}

#[test]
fn kv_format() {
    let dir = workdir("kv");
    let output = logsum(&dir, &["app.log", "--skip", "--format", "kv"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text(&output.stdout), KV);
}

#[test]
fn out_writes_the_same_to_file() {
    // --out を付けても標準出力はそのまま。ファイルにも同じ形式で書く。オプションの順は問わない。
    let dir = workdir("out");
    let output = logsum(
        &dir,
        &["app.log", "--out", "result.txt", "--format", "kv", "--skip"],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text(&output.stdout), KV);
    assert_eq!(fs::read_to_string(dir.join("result.txt")).unwrap(), KV);
}

#[test]
fn unwritable_out_fails_before_reading() {
    // 書けない出力先は、入力を読む前に失敗にする。標準出力には何も書かない。
    let dir = workdir("unwritable");
    let output = logsum(
        &dir,
        &["app.log", "--skip", "--out", "no-such-dir/result.txt"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(text(&output.stderr).contains("no-such-dir/result.txt"));
}

#[test]
fn usage_errors_exit_2() {
    let dir = workdir("usage");
    for args in [
        &[][..],
        &["app.log", "--format", "xml"][..],
        &["app.log", "--out"][..],
    ] {
        let output = logsum(&dir, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}
