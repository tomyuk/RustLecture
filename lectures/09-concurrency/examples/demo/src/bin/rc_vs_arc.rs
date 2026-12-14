//! 第5節：同じカウンタを、単一スレッド用と複数スレッド用で書き比べる。
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // 単一スレッド：Rc で所有を共有し、RefCell で中身を変更する。
    let local = Rc::new(RefCell::new(0));
    let alias = Rc::clone(&local);
    *alias.borrow_mut() += 1;
    *local.borrow_mut() += 1;
    println!(
        "Rc<RefCell>: value={} owners={}",
        local.borrow(),
        Rc::strong_count(&local)
    );

    // 複数スレッド：Arc で所有を共有し、Mutex で中身を変更する。
    let shared = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let shared = Arc::clone(&shared);
            thread::spawn(move || {
                // lock() の戻り値 MutexGuard が生きている間だけ、中身に触れられる。
                *shared.lock().unwrap() += 1;
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    // スレッドが全部終わったので、所有者は shared だけに戻っている。
    println!(
        "Arc<Mutex>: value={} owners={}",
        shared.lock().unwrap(),
        Arc::strong_count(&shared)
    );
}
