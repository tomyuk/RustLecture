// 期待する診断: error[E0004]（non-exhaustive patterns: `LoadError::Parse { .. }` not covered）
// 失敗の種類を enum にしておくと、種類を一つ足したときに、扱い忘れた match が
// すべてコンパイルエラーになる。例外の catch 漏れを、型で見つけられる。
// 直し方: Parse の腕を足す。まとめて扱ってよいなら _ を使うが、種類追加の検出は失われる。
#[derive(Debug)]
enum LoadError {
    Io(String),
    Parse { line: usize },
}

fn exit_code(error: &LoadError) -> u8 {
    match error {
        LoadError::Io(_) => 2,
    }
}

fn main() {
    println!("{}", exit_code(&LoadError::Io("missing".into())));
    let _ = LoadError::Parse { line: 1 };
}
