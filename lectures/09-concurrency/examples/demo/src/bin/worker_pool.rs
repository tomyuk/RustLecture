//! 第8節：スレッド数を固定し、仕事をチャネルで配る。
use logsum::parse::{Policy, parse_text};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

const WORKERS: usize = 3;

fn main() {
    // 仕事：10 個の「ファイルの中身」。ファイルごとにスレッドを立てる load_scoped と違い、件数が増えてもスレッドは 3 本のまま。
    let jobs: Vec<String> = (0..10)
        .map(|i| format!("INFO|job{i}\nERROR|job{i}"))
        .collect();

    let (job_tx, job_rx) = mpsc::channel::<(usize, String)>();
    let (result_tx, result_rx) = mpsc::channel();
    // Receiver は一つしかないので、複数のワーカーで分け合うには Arc<Mutex<_>> で包む。
    let job_rx = Arc::new(Mutex::new(job_rx));

    let workers: Vec<_> = (0..WORKERS)
        .map(|id| {
            let job_rx = Arc::clone(&job_rx);
            let result_tx = result_tx.clone();
            thread::spawn(move || {
                loop {
                    // ロックは recv の間だけ。let で受けた時点で guard は drop される。
                    let job = job_rx.lock().unwrap().recv();
                    let Ok((index, text)) = job else { break }; // 送信側が閉じたら終わり
                    let count = parse_text(&text, Policy::Stop).map(|p| p.records.len());
                    let _ = result_tx.send((index, id, count));
                }
            })
        })
        .collect();
    drop(result_tx); // 手元の送信側を閉じないと、結果の受信が終わらない

    for job in jobs.into_iter().enumerate() {
        job_tx.send(job).expect("ワーカーは生きている");
    }
    drop(job_tx); // 仕事の送信を閉じる。ワーカーの recv が Err になり、ループを抜ける

    // 結果は終わった順に届くので、index で並べ直す。
    let mut results: Vec<_> = result_rx.into_iter().collect();
    results.sort_by_key(|(index, _, _)| *index);
    for handle in workers {
        handle.join().expect("ワーカーはパニックしない");
    }

    let total: usize = results.iter().filter_map(|(_, _, c)| c.as_ref().ok()).sum();
    println!("jobs={} workers={WORKERS} records={total}", results.len());
}
