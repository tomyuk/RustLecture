//! CLI の入口。引数を読み、ライブラリの `run_path` を呼び、結果を終了コードにする。
//! 判断の中身はライブラリにあり、ここには「外の世界との接続」だけを置く。

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 1 {
        // 使い方の誤りは 2。入力や出力の失敗（1）と区別する。
        eprintln!("usage: log-summary PATH");
        return ExitCode::from(2);
    }
    // lock() で標準出力を一度だけ確保し、その間は他のスレッドの出力と混ざらない。
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    match lecture08_reference::run_path(std::path::Path::new(&args[0]), &mut out) {
        Ok(()) => {
            // 書き込みがバッファに溜まっている場合、flush で初めて失敗が分かることがある。
            if let Err(e) = out.flush() {
                eprintln!("output: {e}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}
