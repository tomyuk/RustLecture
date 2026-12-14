//! 第6節：Mutex 以外の同期。整数ならアトミック、読みが多いなら RwLock。
use std::collections::HashMap;
use std::sync::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let lines = [
        "INFO|a", "ERROR|b", "WARN|c", "ERROR|d", "INFO|e", "ERROR|f",
    ];

    // 件数を数えるだけなら、ロックのいらない AtomicUsize で足りる。
    // 独立したカウンタなので Ordering::Relaxed でよい（他のメモリ操作との順序を必要としない）。
    let errors = AtomicUsize::new(0);
    // 設定のように「読むことが多く、書くことが少ない」値は RwLock に入れる。
    let labels = RwLock::new(HashMap::from([("ERROR", "エラー")]));

    thread::scope(|s| {
        for chunk in lines.chunks(2) {
            let errors = &errors;
            let labels = &labels;
            s.spawn(move || {
                for line in chunk {
                    if line.starts_with("ERROR") {
                        errors.fetch_add(1, Ordering::Relaxed);
                    }
                }
                // read() は複数のスレッドが同時に取れる。
                let map = labels.read().unwrap();
                let _ = map.get("ERROR");
            });
        }
    });
    // write() は一つのスレッドだけが取れる。read 中の相手がいなくなるまで待つ。
    labels.write().unwrap().insert("WARN", "警告");

    println!("errors={}", errors.load(Ordering::Relaxed));
    let map = labels.read().unwrap();
    let mut keys: Vec<_> = map.keys().collect();
    keys.sort();
    println!("labels={keys:?}");
}
