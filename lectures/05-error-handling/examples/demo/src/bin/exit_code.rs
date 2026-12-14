//! 第8節：main から失敗を返し、終了コードと原因の連鎖を表示する。
use logsum::error::*;
use logsum::parse::*;
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

/// エラーと、その source() を順にたどって表示する。
fn report(error: &dyn Error) {
    eprintln!("error: {error}");
    let mut cause = error.source();
    while let Some(inner) = cause {
        eprintln!("  caused by: {inner}");
        cause = inner.source();
    }
}

/// 種類ごとに終了コードを変える。シェルや CI はこの数字で失敗の種類を判断できる。
fn code_for(error: &LoadError) -> u8 {
    match error {
        LoadError::Io { .. } => 2,
        LoadError::Parse(_) => 3,
    }
}

fn main() -> ExitCode {
    // 引数がなければ、同梱のサンプルを読む。
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("shared/data/sample.log"));

    match load(&path, Policy::Stop) {
        Ok(parsed) => {
            println!("records={}", parsed.records.len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            report(&error);
            ExitCode::from(code_for(&error))
        }
    }
}
