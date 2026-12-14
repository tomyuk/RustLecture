// 期待する診断: error[E0277]（`Rc<i32>` cannot be sent between threads safely）
// Rc の参照カウントは原子的でない操作で増減する。二つのスレッドが同時に clone や drop を
// すると、カウントが壊れる。だから Rc は Send を実装していない。
// 直し方: std::sync::Arc に置き換える。
use std::{rc::Rc, thread};

fn main() {
    let n = Rc::new(1);
    let handle = thread::spawn(move || println!("{n}"));
    handle.join().unwrap();
}
