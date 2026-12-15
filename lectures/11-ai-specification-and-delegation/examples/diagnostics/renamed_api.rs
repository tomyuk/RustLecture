// 期待する診断: error[E0425]（cannot find function `count_at_least` in this scope）
// 凍結した受け入れテストは公開 API の名前で呼ぶ。委任先が名前を「より良く」変えると、テストがコンパイルできない。
// 直し方: テストではなく実装側を契約の名前 count_at_least に戻す。名前を変えたいなら ADR で契約を改訂する。
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Level {
    Info,
    Error,
}

// 委任先が付けた名前。契約（acceptance.rs.in）は count_at_least を呼ぶ。
fn count_above_or_equal(levels: &[Level], minimum: Level) -> usize {
    levels.iter().filter(|level| **level >= minimum).count()
}

fn main() {
    let levels = [Level::Info, Level::Error];
    assert_eq!(count_at_least(&levels, Level::Error), 1);
    let _ = count_above_or_equal(&levels, Level::Info);
}
