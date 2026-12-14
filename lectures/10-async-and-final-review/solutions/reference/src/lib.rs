//! 第10回の題材：待ち時間のある処理を、Tokio のランタイムの上で組み立てる。
//!
//! どの関数も `async fn` で、呼んだ時点では何も動かない（Future を返すだけ）。
//! 実際に動かすのは、呼び出し元がランタイムで `.await` したとき。

use std::time::Duration;
use tokio::time::{error::Elapsed, sleep, timeout};

/// `delay` だけ待ってから `value` を返す。
///
/// `tokio::time::sleep` は「この時刻まで起こさないで」とランタイムに登録して譲る。
/// 待っている間、スレッドはほかのタスクを進められる（`std::thread::sleep` とは違う）。
pub async fn wait_value(value: u32, delay: Duration) -> u32 {
    sleep(delay).await;
    value
}

/// 10ms 待つ処理と 20ms 待つ処理を重ねて実行し、入力の順に並べて返す。
///
/// 順に `.await` すると合計 30ms かかるが、二つを先に起動しておけば約 20ms で終わる。
pub async fn collect_pair() -> Result<(u32, u32), tokio::task::JoinError> {
    // JoinSet：起動したタスクの集まり。終わった順に結果を取り出せる。
    let mut tasks = tokio::task::JoinSet::new();
    // spawn した時点でタスクはランタイムに登録され、await を待たずに進み始める。
    // 結果に添字を付けておくのは、終わる順が入力の順と同じとは限らないから。
    tasks.spawn(async { (0, wait_value(3, Duration::from_millis(10)).await) });
    tasks.spawn(async { (1, wait_value(5, Duration::from_millis(20)).await) });
    let mut values = [0; 2];
    // join_next は終わった順に Some(結果) を返し、全部取り出すと None。
    while let Some(result) = tasks.join_next().await {
        // result は Result<(usize, u32), JoinError>。タスクがパニックしたら JoinError。
        let (index, value) = result?;
        values[index] = value;
    }
    Ok((values[0], values[1]))
}

/// `limit` までに終わらなければ `Err(Elapsed)` を返す。
///
/// 期限が来ると、`timeout` は中の Future を drop する。それがキャンセルの正体で、
/// 中の処理はその時点の `.await` から先へ進まず、ローカルな値は片付けられる。
pub async fn bounded_value(delay: Duration, limit: Duration) -> Result<u32, Elapsed> {
    timeout(limit, wait_value(7, delay)).await
}

/// CPU を使う計算を、非同期のスレッドを塞がないように別のスレッドで行う。
///
/// `values` は `move` で別スレッドへ渡す（`spawn_blocking` は `'static` を要求する）。
/// 合計は `u64` に広げてから足す。`u32` のまま足すと、大きな値であふれる。
pub async fn blocking_sum(values: Vec<u32>) -> Result<u64, tokio::task::JoinError> {
    tokio::task::spawn_blocking(move || values.into_iter().map(u64::from).sum()).await
}
