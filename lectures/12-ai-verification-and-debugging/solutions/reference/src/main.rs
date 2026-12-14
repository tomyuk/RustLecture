use std::io::Write;
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let config = match lecture12_reference::parse_args(&args) {
        Ok(config) => config,
        Err(_) => {
            eprintln!("usage: log-summary [--min-level INFO|WARN|ERROR] PATH");
            return std::process::ExitCode::from(2);
        }
    };
    let text = match std::fs::read_to_string(&config.path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("input: {error}");
            return std::process::ExitCode::from(1);
        }
    };
    let summary = match lecture12_reference::summarize_filtered(&text, config.minimum) {
        Ok(summary) => summary,
        Err(error) => {
            eprintln!("{error}");
            return std::process::ExitCode::from(1);
        }
    };
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    if let Err(error) =
        lecture12_reference::write_summary(&mut output, &summary).and_then(|()| output.flush())
    {
        eprintln!("output: {error}");
        return std::process::ExitCode::from(1);
    }
    std::process::ExitCode::SUCCESS
}
