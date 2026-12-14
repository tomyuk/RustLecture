// 期待する診断: error[E0004]（non-exhaustive patterns: `Check::Failed` and `Check::NotRun` not covered）
// 検査結果のうち「通った」しか扱わない gate は、未実行（NotRun）を見落とす。
// レビューで「未実行を合格と報告しない」ことを、型の網羅性で強制できる。
// 直し方: Failed と NotRun の腕を足し、どちらも false を返す。
enum Check {
    Passed,
    Failed,
    NotRun,
}

fn gate(c: Check) -> bool {
    match c {
        Check::Passed => true,
    }
}

fn main() {
    let _ = gate(Check::NotRun);
    let _ = Check::Failed;
}
