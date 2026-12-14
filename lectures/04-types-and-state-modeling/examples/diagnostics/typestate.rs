// 期待する診断: error[E0599]（no method named `finish` found for struct `Job<Pending>`）
// finish は Job<Running> にだけ定義されている。開始していない仕事を完了させる呼び出しは、
// 実行時の検査ではなくコンパイル時に拒否される（型状態パターン）。
// 直し方: Job::new().start().finish(3) と、start を経由する。
use std::marker::PhantomData;

struct Pending;
struct Running;

struct Job<S> {
    name: String,
    _state: PhantomData<S>,
}

impl Job<Pending> {
    fn new(name: &str) -> Self {
        Job {
            name: name.to_string(),
            _state: PhantomData,
        }
    }
    fn start(self) -> Job<Running> {
        Job {
            name: self.name,
            _state: PhantomData,
        }
    }
}

impl Job<Running> {
    fn finish(self, count: usize) -> String {
        format!("{}: {count}", self.name)
    }
}

fn main() {
    let job = Job::new("集計");
    println!("{}", job.finish(3));
    let _ = Job::new("x").start();
}
