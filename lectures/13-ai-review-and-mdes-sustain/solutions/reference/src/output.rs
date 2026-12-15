//! 集計結果を文字列にする。書き込み先は引数の `Write` に任せる。

use std::io::{self, Write};

use crate::model::Level;
use crate::summary::Summary;

/// 出力に載せる内容をまとめた構造体。借用だけを持ち、出力のたびに複製しない。
#[derive(Debug, Clone, Copy)]
pub struct Report<'a> {
    /// 読んだファイルの数。
    pub files: usize,
    /// 集計結果。
    pub summary: &'a Summary,
    /// 頻出メッセージと件数。
    pub top: &'a [(&'a str, usize)],
    /// `--fail-on` で指定したレベルと、そのレベル以上の記録の件数。指定がなければ `None`。
    pub fail_on: Option<(Level, usize)>,
}

/// 人が読む形式で書く。
pub fn write_text(out: &mut dyn Write, report: &Report<'_>) -> io::Result<()> {
    writeln!(out, "files={} {}", report.files, report.summary)?;
    for (message, count) in report.top {
        writeln!(out, "{count:>4} {message}")?;
    }
    Ok(())
}

/// JSON形式で書く。外部crateを使わず、必要な範囲だけ手で組み立てる。
pub fn write_json(out: &mut dyn Write, report: &Report<'_>) -> io::Result<()> {
    let s = report.summary;
    write!(
        out,
        r#"{{"files":{},"info":{},"warn":{},"error":{},"rejected":{},"top":["#,
        report.files, s.info, s.warn, s.error, s.rejected
    )?;
    for (i, (message, count)) in report.top.iter().enumerate() {
        if i > 0 {
            write!(out, ",")?;
        }
        write!(
            out,
            r#"{{"message":"{}","count":{count}}}"#,
            escape(message)
        )?;
    }
    write!(out, "]")?;
    // 第13回の契約改訂：--fail-on を指定したときだけ項目を足す。指定しない利用者の出力は変えない。
    if let Some((level, count)) = report.fail_on {
        write!(
            out,
            r#","fail_on":{{"level":"{}","count":{count}}}"#,
            level.label()
        )?;
    }
    writeln!(out, "}}")
}

/// JSONの文字列として書けるように、引用符・バックスラッシュ・制御文字をエスケープする。
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            c if c.is_control() => escaped.push_str(&format!("\\u{:04x}", c as u32)),
            c => escaped.push(c),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    // 非公開の escape は、同じファイルの tests module からなら直接試せる。
    #[test]
    fn escape_quotes_and_controls() {
        assert_eq!(escape(r#"a"b\c"#), r#"a\"b\\c"#);
        assert_eq!(escape("x\u{1}"), "x\\u0001");
    }

    #[test]
    fn json_without_top() {
        let summary = Summary::default();
        let report = Report {
            files: 1,
            summary: &summary,
            top: &[],
            fail_on: None,
        };
        let mut out = Vec::new();
        write_json(&mut out, &report).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "{\"files\":1,\"info\":0,\"warn\":0,\"error\":0,\"rejected\":0,\"top\":[]}\n"
        );
    }

    #[test]
    fn json_with_fail_on() {
        let summary = Summary::default();
        let report = Report {
            files: 1,
            summary: &summary,
            top: &[],
            fail_on: Some((Level::Warn, 0)),
        };
        let mut out = Vec::new();
        write_json(&mut out, &report).unwrap();
        assert!(String::from_utf8(out).unwrap().ends_with(
            r#""top":[],"fail_on":{"level":"WARN","count":0}}
"#
        ));
    }
}
