use lecture10_reference::*;
use std::time::Duration;

fn main() {
    // ランタイムを入口で一つ作る。current_thread は、このスレッド一本で全タスクを回す。
    // enable_time は sleep や timeout のためのタイマーを有効にする。
    // #[tokio::main] を使うと、この数行がマクロで生成される（第4節）。
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("runtime")
        // block_on：普通の関数（main）から、Future を最後まで動かして結果を受け取る入口。
        .block_on(async {
            let pair = collect_pair().await.expect("fixed tasks");
            println!("pair={pair:?}");
            // 20ms かかる処理に 1ms の期限を付ける。期限切れで Err になる。
            let result = bounded_value(Duration::from_millis(20), Duration::from_millis(1)).await;
            println!("timed_out={}", result.is_err());
        });
}
