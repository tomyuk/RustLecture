//! 第12節：logsum の `fetch_until` を、仮想時刻の上で動かす。
//!
//! 待ち時間の違う三つの読み込み元を同時に読み、締め切り 100ms までに終わったものだけを集める。
//! 時計を止めて始めるので、実際には待たず、結果も毎回同じになる。
use std::time::Duration;

use logsum::fetch::{FakeFetch, fetch_until};
use logsum::parse::Policy;
use tokio::time::Instant;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("runtime");
    runtime.block_on(async {
        let fake = FakeFetch::default()
            .with("fast", ms(10), "INFO|a\nERROR|b\n")
            .with("medium", ms(80), "WARN|c\n")
            .with("slow", ms(500), "ERROR|d\n");
        let names = ["slow", "fast", "medium"].map(String::from).to_vec();

        let start = Instant::now();
        // fake と names は所有権ごと渡す。中で spawn するタスクが 'static を求めるため。
        let partial = fetch_until(fake, names, ms(100), Policy::Stop).await;
        println!("elapsed: {:?}", start.elapsed());
        for (name, result) in &partial.done {
            let records = result.as_ref().map(|p| p.records.len());
            println!("done    {name}: {records:?}");
        }
        // slow は締め切りの時点で中止される。500ms まで待たない。
        println!("pending {:?}", partial.pending);
    });
}
