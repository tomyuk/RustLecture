use lecture11_starter::*;
#[test]
fn legacy_arguments() {
    let c = parse_args(&["sample.log".into()]).unwrap();
    assert_eq!(c.minimum, Level::Info);
    assert_eq!(
        parse_args(&["--help".into()]).unwrap().path,
        std::path::PathBuf::from("--help")
    );
    assert_eq!(c.path, std::path::PathBuf::from("sample.log"));
}
#[test]
fn explicit_minimum() {
    let c = parse_args(&["--min-level".into(), "WARN".into(), "sample.log".into()]).unwrap();
    assert_eq!(c.minimum, Level::Warn);
}
#[test]
fn reject_unknown_level() {
    assert!(parse_args(&["--min-level".into(), "DEBUG".into(), "sample.log".into()]).is_err());
}
#[test]
fn selection() {
    let s = summarize_filtered("INFO|a\nWARN|b\nERROR|c", Level::Warn).unwrap();
    assert_eq!(
        s,
        Summary {
            info: 0,
            warn: 1,
            error: 1
        }
    );
}
#[test]
fn strict_before_filter() {
    let e = summarize_filtered("INFO|a\nBROKEN\nWARN|b", Level::Warn).unwrap_err();
    assert_eq!(e.line, 2);
}
#[test]
fn empty_input() {
    assert_eq!(
        summarize_filtered("", Level::Error).unwrap(),
        Summary {
            info: 0,
            warn: 0,
            error: 0
        }
    );
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn preserve_message_rules() {
    assert!(summarize_filtered("INFO|\nWARN|x", Level::Warn).is_err());
    assert!(summarize_filtered("DEBUG|x\nWARN|y", Level::Warn).is_err());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn no_matching_records() {
    assert_eq!(summarize_filtered("INFO|x", Level::Error).unwrap().error, 0);
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn argument_count() {
    assert!(parse_args(&[]).is_err());
    assert!(parse_args(&["--min-level".into(), "WARN".into()]).is_err());
    assert!(parse_args(&["--min-level".into()]).is_err());
}
#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn output_failure() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("blocked"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert!(
        write_summary(
            &mut Broken,
            &Summary {
                info: 0,
                warn: 0,
                error: 0
            }
        )
        .is_err()
    );
}
