//! 第9回の要求。授業内6件、事後課題4件（`--ignored` で実行）。

use std::path::{Path, PathBuf};
use std::process::Command;

use logsum::app::merge;
use logsum::batch::{load_rayon, load_scoped};
use logsum::error::LoadError;
use logsum::parse::Policy;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn paths() -> Vec<PathBuf> {
    vec![
        fixture("app.log"),
        fixture("second.log"),
        fixture("broken.log"),
    ]
}

#[test]
fn scoped_keeps_input_order() {
    let parts = load_scoped(&paths(), Policy::Skip).unwrap();
    let counts: Vec<_> = parts.iter().map(|p| p.records.len()).collect();
    assert_eq!(counts, vec![6, 2, 2]);
}

#[test]
fn rayon_keeps_input_order() {
    let parts = load_rayon(&paths(), Policy::Skip).unwrap();
    let counts: Vec<_> = parts.iter().map(|p| p.records.len()).collect();
    assert_eq!(counts, vec![6, 2, 2]);
}

#[test]
fn scoped_and_rayon_agree() {
    assert_eq!(
        merge(load_scoped(&paths(), Policy::Skip).unwrap()),
        merge(load_rayon(&paths(), Policy::Skip).unwrap())
    );
}

#[test]
fn first_failure_in_input_order() {
    let mut paths = paths();
    paths.insert(1, fixture("absent.log"));
    // absent.log（入力2番目）と broken.log（4番目）の両方が失敗する。先に並んでいる方を返す。
    let error = load_scoped(&paths, Policy::Stop).unwrap_err();
    assert!(matches!(error, LoadError::Io { path, .. } if path.ends_with("absent.log")));
}

#[test]
fn merge_moves_all_records() {
    let merged = merge(load_rayon(&paths(), Policy::Skip).unwrap());
    assert_eq!((merged.records.len(), merged.rejected.len()), (10, 1));
}

#[test]
fn cli_modes_print_same_report() {
    let run = |mode: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_logsum"))
            .args(["app.log", "second.log", "--mode", mode])
            .current_dir(fixture(""))
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    let sequential = run("sequential");
    assert_eq!(run("scoped"), sequential);
    assert_eq!(run("rayon"), sequential);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn empty_path_list() {
    assert!(load_scoped(&[], Policy::Stop).unwrap().is_empty());
    assert!(load_rayon(&[], Policy::Stop).unwrap().is_empty());
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn many_files_scoped() {
    let paths = vec![fixture("second.log"); 64];
    assert_eq!(
        merge(load_scoped(&paths, Policy::Stop).unwrap())
            .records
            .len(),
        128
    );
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn rayon_reports_parse_error() {
    let error = load_rayon(&[fixture("broken.log")], Policy::Stop).unwrap_err();
    assert!(matches!(error, LoadError::Parse(e) if e.line == 2));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn paths_are_borrowed_not_moved() {
    let paths = paths();
    let _ = load_scoped(&paths, Policy::Skip);
    // load_scoped は借用だけなので、呼んだあとも paths を使える。
    assert_eq!(paths.len(), 3);
}
