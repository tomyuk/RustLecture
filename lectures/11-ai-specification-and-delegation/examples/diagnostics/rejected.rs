// 期待する診断: error[E0004]（non-exhaustive patterns: `Level::Warn` and `Level::Error` not covered）
// AI に委任したコードでも、enum のすべての値を扱う義務はコンパイラが検査する。
// 仕様にある三つのレベルのうち、Info しか扱っていない。
// 直し方: Warn と Error の腕を足す。_ でまとめると、レベルを足したときの検出が失われる。
enum Level {
    Info,
    Warn,
    Error,
}

fn label(x: Level) -> u8 {
    match x {
        Level::Info => 0,
    }
}

fn main() {
    let _ = label(Level::Warn);
    let _ = Level::Error;
}
