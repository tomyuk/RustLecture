// 期待する診断: error[E0308]（mismatched types: expected `ExitCode`, found integer）
// 契約は「終了コード 3」だが、main の戻り値の型は ExitCode。整数をそのまま返すことはできない。
// 直し方: ExitCode::from(3) を返す。数値の意味（3 = 閾値を超えた）は型の外にあるので、ADR と受け入れテストで固定する。
use std::process::ExitCode;

fn main() -> ExitCode {
    let failed = true;
    if failed {
        return 3;
    }
    ExitCode::SUCCESS
}
