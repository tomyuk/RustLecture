use lecture09_reference::*;
fn main() -> std::process::ExitCode {
    let paths: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    match parallel(&paths) {
        Ok(records) => {
            println!("records={}", records.len());
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error:?}");
            std::process::ExitCode::from(1)
        }
    }
}
