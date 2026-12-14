// 期待する診断: error[E0728]（`await` is only allowed inside `async` functions and blocks）
// .await は「ここで待つ間、ほかの処理に実行を譲る」という印。譲る相手（ランタイム）との
// やり取りは async の本体の中でしか書けない。普通の関数は途中で中断できない。
// 直し方: fn total() を async fn total() にする。呼び出し側も async にするか、block_on に渡す。
async fn value() -> u32 {
    7
}

fn total() -> u32 {
    value().await + 1
}

fn main() {
    println!("{}", total());
}
