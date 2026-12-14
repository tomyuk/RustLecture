// 期待する診断: error[E0277]（`RefCell<usize>` cannot be shared between threads safely）
// thread::scope なら借用をスレッドへ渡せるが、渡す &T が Send であるには T: Sync が必要。
// RefCell の借用検査は実行時の非原子的なカウンタなので、RefCell は Sync ではない。
// 直し方: Mutex<usize>（または AtomicUsize）を使う。
use std::cell::RefCell;
use std::thread;

fn main() {
    let total = RefCell::new(0_usize);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| *total.borrow_mut() += 1);
        }
    });
    println!("{}", total.into_inner());
}
