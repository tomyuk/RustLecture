// 期待する診断: error[E0004]（non-exhaustive patterns: `Verdict::Fail { .. }` not covered）
// AI に委任したコードでも、enum のすべての値を扱う義務はコンパイラが検査する。
// 判定の結果を終了コードに変える関数が、Pass しか扱っていない。
// 直し方: Fail の腕を足して 3 を返す。_ でまとめると、variant を足したときの検出が失われる。
enum Verdict {
    Pass,
    Fail { count: usize },
}

fn exit_code(verdict: Verdict) -> u8 {
    match verdict {
        Verdict::Pass => 0,
    }
}

fn main() {
    let _ = exit_code(Verdict::Pass);
    let _ = Verdict::Fail { count: 1 };
}
