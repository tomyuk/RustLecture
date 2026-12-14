use lecture09_starter::*;

fn files(dir: &TempDir) -> Vec<std::path::PathBuf> {
    let a = dir.0.join("a");
    let b = dir.0.join("b");
    std::fs::write(&a, "INFO|起動\n").unwrap();
    std::fs::write(&b, "WARN|注意\nERROR|失敗\n").unwrap();
    vec![a, b]
}
#[test]
fn empty_batch() {
    assert!(parallel(&[]).unwrap().is_empty());
}
#[test]
fn all_records() {
    let dir = TempDir::new();
    assert_eq!(parallel(&files(&dir)).unwrap().len(), 3);
}
#[test]
fn input_order() {
    let dir = TempDir::new();
    let records = parallel(&files(&dir)).unwrap();
    assert_eq!(records[0].message, "起動");
    assert_eq!(records[2].message, "失敗");
}
#[test]
fn missing_input() {
    let dir = TempDir::new();
    assert!(matches!(
        parallel(&[dir.0.join("missing")]),
        Err(BatchError::Load { index: 0, .. })
    ));
}
#[test]
fn invalid_input() {
    let dir = TempDir::new();
    let mut paths = files(&dir);
    let bad = dir.0.join("bad");
    std::fs::write(&bad, "BAD|x").unwrap();
    paths.push(bad);
    assert!(matches!(
        parallel(&paths),
        Err(BatchError::Load { index: 2, .. })
    ));
}
#[test]
fn bounded_workers() {
    assert!(matches!(
        parallel(&vec![std::path::PathBuf::from("x"); 33]),
        Err(BatchError::TooManyFiles)
    ));
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn shared_success() {
    let dir = TempDir::new();
    assert_eq!(shared_count(&files(&dir)).unwrap(), 3);
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn same_as_channel() {
    let dir = TempDir::new();
    let paths = files(&dir);
    assert_eq!(shared_count(&paths), channel_count(&paths));
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn shared_failure() {
    let dir = TempDir::new();
    assert!(shared_count(&[dir.0.join("missing")]).is_err());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn shared_empty() {
    assert_eq!(shared_count(&[]).unwrap(), 0);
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
