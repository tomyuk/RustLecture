//! 第7節：キャンセルは Future の drop。途中まで進んだ処理は、そこで捨てられる。
use std::time::Duration;
use tokio::time::{sleep, timeout};

/// 三件を一件ずつ「受信」してローカルな Vec に貯め、最後にまとめて返す。
async fn receive_three(log: &mut Vec<String>) -> Vec<u32> {
    let mut received = Vec::new();
    for n in 1..=3 {
        sleep(Duration::from_millis(10)).await;
        received.push(n);
        log.push(format!("received {n}"));
    }
    received
}

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("runtime");
    runtime.block_on(async {
        // 25ms で打ち切る。二件目までは受信したが、received（ローカルな Vec）は Future ごと捨てられる。
        let mut log = Vec::new();
        let result = timeout(Duration::from_millis(25), receive_three(&mut log)).await;
        println!("result: {result:?}");
        // 外へ書き出した作用（log）は残る。キャンセルは巻き戻しではない。
        println!("log: {log:?}");

        // JoinHandle::abort：spawn したタスクを外から止める。
        let handle = tokio::spawn(async {
            sleep(Duration::from_secs(60)).await;
            "finished"
        });
        handle.abort();
        let joined = handle.await;
        println!("aborted: {}", joined.is_err_and(|e| e.is_cancelled()));
    });
}
