use lecture06_starter::*;

fn sample() -> Vec<Record> {
    vec![
        Record::new(Level::Info, "a".into()),
        Record::new(Level::Error, "b".into()),
    ]
}
#[test]
fn empty_summary() {
    assert_eq!(summarize(&[]).render(), "INFO=0 WARN=0 ERROR=0\n");
}
#[test]
fn memory_output() {
    let mut sink = MemorySink::default();
    publish(&sample(), &mut sink).unwrap();
    assert_eq!(sink.values, ["INFO=1 WARN=0 ERROR=1\n"]);
}
#[test]
fn repeated_output() {
    let mut sink = MemorySink::default();
    publish(&[], &mut sink).unwrap();
    publish(&[], &mut sink).unwrap();
    assert_eq!(sink.values.len(), 2);
}
#[test]
fn writer_output() {
    let mut sink = WriterSink(Vec::new());
    publish(&sample(), &mut sink).unwrap();
    assert_eq!(sink.0, b"INFO=1 WARN=0 ERROR=1\n");
}
#[test]
fn error_propagates() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("blocked"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert!(publish(&[], &mut WriterSink(Broken)).is_err());
}
#[test]
fn count_warn() {
    assert_eq!(summarize(&[Record::new(Level::Warn, "x".into())]).warn, 1);
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn dynamic_sink() {
    let mut sink = WriterSink(Vec::new());
    publish_dyn(&sample(), &mut sink).unwrap();
    assert_eq!(sink.0, b"INFO=1 WARN=0 ERROR=1\n");
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn boxed_sink() {
    let mut sink: Box<dyn SummarySink<Error = std::io::Error>> = Box::new(WriterSink(Vec::new()));
    assert!(publish_dyn(&[], sink.as_mut()).is_ok());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn real_file() {
    let dir = TempDir::new();
    let path = dir.0.join("out");
    let mut sink = WriterSink(std::fs::File::create(&path).unwrap());
    publish(&sample(), &mut sink).unwrap();
    drop(sink);
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "INFO=1 WARN=0 ERROR=1\n"
    );
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn changed_format_sink() {
    struct Counts(Vec<usize>);
    impl SummarySink for Counts {
        type Error = std::convert::Infallible;
        fn emit(&mut self, s: &Summary) -> Result<(), Self::Error> {
            self.0.push(s.info + s.warn + s.error);
            Ok(())
        }
    }
    let mut sink = Counts(vec![]);
    publish(&sample(), &mut sink).unwrap();
    assert_eq!(sink.0, [2]);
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
