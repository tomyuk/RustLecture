use lecture05_starter::*;

#[test]
fn valid() {
    assert_eq!(parse_line("INFO|起動", 1).unwrap().message, "起動");
}
#[test]
fn delimiter() {
    assert_eq!(parse_line("INFO", 3).unwrap_err().line, 3);
}
#[test]
fn invalid_level() {
    assert_eq!(
        parse_line("DEBUG|x", 1).unwrap_err().reason,
        "unknown level"
    );
}
#[test]
fn empty_message() {
    assert_eq!(parse_line("INFO|", 1).unwrap_err().reason, "empty message");
}
#[test]
fn correct_line() {
    assert_eq!(parse_text("INFO|ok\nBAD|x").unwrap_err().line, 2);
}
#[test]
fn pipe_in_message() {
    assert_eq!(parse_line("WARN|a|b", 1).unwrap().message, "a|b");
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn empty_file() {
    assert!(parse_text("").unwrap().is_empty());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn blank_line() {
    assert_eq!(parse_text("\n").unwrap_err().line, 1);
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn missing_file() {
    let dir = TempDir::new();
    assert!(matches!(
        load_records(&dir.0.join("absent")),
        Err(LoadError::Io(_))
    ));
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn crlf_file() {
    let dir = TempDir::new();
    let path = dir.0.join("log.txt");
    std::fs::write(&path, "INFO|ok\r\nWARN|注意\r\n").unwrap();
    assert_eq!(load_records(&path).unwrap().len(), 2);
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
