//! 第5節：順に await する場合と、重ねる場合の時間を、仮想時刻で比べる。
use std::time::Duration;
use tokio::time::{Instant, sleep};

/// `delay` だけ待ってから `value` を返す。
///
/// `tokio::time::sleep` は「この時刻まで起こさないで」とランタイムに登録して譲る。
/// 待っている間、スレッドはほかのタスクを進められる（`std::thread::sleep` とは違う）。
async fn wait_value(value: u32, delay: Duration) -> u32 {
    sleep(delay).await;
    value
}

fn main() {
    // start_paused(true)：時刻を止めた状態で始める。全タスクが待ちに入ると、
    // ランタイムは次に起きるべき時刻まで時計を進める。実際には待たないので、結果が毎回同じになる。
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("runtime");
    runtime.block_on(async {
        // 順に await：一つ目が終わってから二つ目を始める。
        let start = Instant::now();
        let a = wait_value(3, Duration::from_millis(10)).await;
        let b = wait_value(5, Duration::from_millis(20)).await;
        println!("sequential: {a}+{b} in {:?}", start.elapsed());

        // spawn で先に二つとも起動してから待つ：待ち時間が重なる。
        let start = Instant::now();
        let first = tokio::spawn(wait_value(3, Duration::from_millis(10)));
        let second = tokio::spawn(wait_value(5, Duration::from_millis(20)));
        let (a, b) = (first.await.unwrap(), second.await.unwrap());
        println!("spawned:    {a}+{b} in {:?}", start.elapsed());

        // Future を作っただけでは、時間は進まない（遅延評価）。
        let start = Instant::now();
        let lazy = wait_value(1, Duration::from_millis(50));
        println!("created future, elapsed {:?}", start.elapsed());
        lazy.await;
        println!("awaited future, elapsed {:?}", start.elapsed());
    });
}
