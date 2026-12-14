//! 第5回の要求。授業内6件、事後課題4件（`--ignored` で実行）。

use std::error::Error as _;
use std::path::Path;

use logsum::error::{LoadError, ParseError, ParseErrorKind};
use logsum::model::Level;
use logsum::parse::{Policy, load, parse_line, parse_text};

#[test]
fn parse_line_accepts_valid() {
    let record = parse_line("warn|再試行", 1).unwrap();
    assert_eq!(
        (record.level, record.message.as_str()),
        (Level::Warn, "再試行")
    );
}

#[test]
fn parse_line_reports_reason_and_line() {
    assert_eq!(
        parse_line("INFO", 7),
        Err(ParseError {
            line: 7,
            kind: ParseErrorKind::MissingSeparator
        })
    );
    assert_eq!(
        parse_line("TRACE|x", 2).unwrap_err().kind,
        ParseErrorKind::UnknownLevel("TRACE".into())
    );
}

#[test]
fn stop_policy_returns_first_error() {
    let error = parse_text("INFO|a\n\nbroken\nERROR|b\n", Policy::Stop).unwrap_err();
    // 空行も行番号に数えるので、broken は3行目。
    assert_eq!(error.line, 3);
}

#[test]
fn skip_policy_collects_errors() {
    let parsed = parse_text("INFO|a\nbroken\nTRACE|x\nERROR|b\n", Policy::Skip).unwrap();
    assert_eq!(parsed.records.len(), 2);
    let lines: Vec<_> = parsed.rejected.iter().map(|e| e.line).collect();
    assert_eq!(lines, vec![2, 3]);
}

#[test]
fn display_messages_are_readable() {
    let error = parse_line("|x", 4).unwrap_err();
    assert_eq!(error.to_string(), "4行目: レベルまたはメッセージが空です");
}

#[test]
fn missing_file_keeps_path_and_source() {
    let error = load(Path::new("no/such/file.log"), Policy::Stop).unwrap_err();
    assert!(matches!(&error, LoadError::Io { path, .. } if path.ends_with("file.log")));
    // source() で元の io::Error までたどれる。
    assert!(error.source().is_some());
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn comments_are_not_errors() {
    let parsed = parse_text("# comment\nINFO|a\n", Policy::Stop).unwrap();
    assert_eq!(parsed.records.len(), 1);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn default_policy_is_stop() {
    assert_eq!(Policy::default(), Policy::Stop);
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn parse_error_converts_into_load_error() {
    fn convert() -> Result<(), LoadError> {
        parse_text("broken", Policy::Stop)?;
        Ok(())
    }
    assert!(matches!(convert(), Err(LoadError::Parse(e)) if e.line == 1));
}

#[test]
#[ignore = "事後課題: --ignoredで実行"]
fn skip_policy_never_fails() {
    assert!(
        parse_text("a\nb\nc", Policy::Skip)
            .unwrap()
            .records
            .is_empty()
    );
}
