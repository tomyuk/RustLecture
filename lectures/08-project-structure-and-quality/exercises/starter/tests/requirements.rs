//! 統合テスト：クレートの外から、公開 API と CLI（実行ファイル）を確かめる。
use lecture08_starter::*;

#[test]
fn text_summary() {
    assert_eq!(summarize_text("INFO|a\nERROR|b").unwrap().error, 1);
}
#[test]
fn empty_text() {
    assert_eq!(summarize_text("").unwrap().info, 0);
}
#[test]
fn parse_failure() {
    assert_eq!(summarize_text("x").unwrap_err().line, 1);
}
fn command() -> std::process::Command {
    std::process::Command::new(env!("CARGO_BIN_EXE_lecture08-starter"))
}
#[test]
fn cli_success() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/sample.log");
    let out = command().arg(file).output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"INFO=1 WARN=1 ERROR=1\n");
    assert!(out.stderr.is_empty());
}
#[test]
fn cli_bad_input() {
    let dir = TempDir::new();
    let path = dir.0.join("bad");
    std::fs::write(&path, "BAD|x").unwrap();
    let out = command().arg(path).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8(out.stderr).unwrap().contains("line 1"));
}
#[test]
fn cli_usage() {
    let out = command().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn missing_file() {
    let dir = TempDir::new();
    let out = command().arg(dir.0.join("missing")).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn too_many_args() {
    let out = command().args(["one", "two"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn writer_failure() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("blocked"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/sample.log");
    assert!(matches!(run_path(&path, &mut Broken), Err(AppError::Io(_))));
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn empty_file() {
    let dir = TempDir::new();
    let path = dir.0.join("empty");
    std::fs::write(&path, "").unwrap();
    let out = command().arg(path).output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"INFO=0 WARN=0 ERROR=0\n");
}

struct TempDir(std::path::PathBuf);
impl TempDir {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "rustlecture-{}-{}-{}",
            std::process::id(),
            n,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
