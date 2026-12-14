//! 第8節：引数の解析を手で書く。clap を使うと、この部分がほぼ宣言だけになる（bin/clap_args.rs）。
use logsum::parse::{Policy, parse_text};
use logsum::summary::Summary;
use std::process::ExitCode;

/// 解析した引数。
#[derive(Debug, PartialEq)]
struct Options {
    format: Format,
    text: Option<String>,
}

#[derive(Debug, PartialEq)]
enum Format {
    Plain,
    Json,
}

/// 引数の列を Options にする。失敗は利用者向けの文言で返す。
fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Options, String> {
    let mut options = Options {
        format: Format::Plain,
        text: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--json" => options.format = Format::Json,
            "--text" => {
                let value = args.next().ok_or("--text には値が要る")?;
                options.text = Some(value);
            }
            "-h" | "--help" => return Err(String::from("usage: args [--json] [--text TEXT]")),
            other => return Err(format!("知らない引数: {other}")),
        }
    }
    Ok(options)
}

fn main() -> ExitCode {
    // 引数がないときは、例として固定の引数を使う。
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        args = vec!["--json".into(), "--text".into(), "INFO|a\nERROR|b".into()];
    }
    let options = match parse_args(args) {
        Ok(o) => o,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let text = options.text.unwrap_or_default();
    // parse_text は Result<Parsed, ParseError> を返す。map で集計に変える。
    match parse_text(&text, Policy::Stop).map(|parsed| Summary::from_parsed(&parsed)) {
        Ok(s) if options.format == Format::Json => {
            println!(
                r#"{{"info":{},"warn":{},"error":{}}}"#,
                s.info, s.warn, s.error
            );
            ExitCode::SUCCESS
        }
        Ok(s) => {
            println!("INFO={} WARN={} ERROR={}", s.info, s.warn, s.error);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}
