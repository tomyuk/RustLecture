// 期待する診断: error[E0733]（recursion in an async fn requires boxing）
// async fn の Future は、本体の途中で保持する値をすべて含む「値」で、大きさが決まっている必要がある。
// 自分自身を await すると、Future の中に同じ Future が入れ子になり、大きさが無限になる。
// 直し方: 再帰呼び出しを Box::pin(countdown(n - 1)).await と箱に入れる。多くの場合はループで書ける。
async fn countdown(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        countdown(n - 1).await + 1
    }
}

fn main() {
    let _ = countdown(3);
}
