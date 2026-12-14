use lecture09_reference::*;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    // args_os は OsString を返す。パスは UTF-8 とは限らないので、String を経由しない。
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    match parallel(&paths) {
        Ok(records) => {
            println!("records={}", records.len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            // BatchError は Display を実装していないので {:?} で表示する。
            eprintln!("{error:?}");
            ExitCode::from(1)
        }
    }
}
