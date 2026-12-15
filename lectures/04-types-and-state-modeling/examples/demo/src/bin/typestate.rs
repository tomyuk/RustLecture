//! 第8節：型状態パターン。状態を型引数で表し、許される遷移だけをメソッドにする。
use logsum::model::*;
use std::marker::PhantomData;

// 状態を表す空の型。値としては使わず、型引数の目印にする。
struct Pending;
struct Running;

struct Job<S> {
    records: Vec<Record>,
    // PhantomData<S> は大きさ0。S を使っていることをコンパイラに伝えるだけ。
    _state: PhantomData<S>,
}

impl Job<Pending> {
    fn new() -> Self {
        Job {
            records: Vec::new(),
            _state: PhantomData,
        }
    }

    /// 開始前だけ、レコードを追加できる。
    fn add(mut self, record: Record) -> Self {
        self.records.push(record);
        self
    }

    /// self を値で受け取る：開始すると、Pending の Job はもう使えない。
    fn start(self) -> Job<Running> {
        Job {
            records: self.records,
            _state: PhantomData,
        }
    }
}

impl Job<Running> {
    /// 実行中だけ、完了できる。結果は logsum の RunState で返す。
    fn finish(self) -> RunState {
        self.records
            .iter()
            .fold(RunState::Pending, |state, _| state.accept())
            .finish()
    }
}

fn main() {
    let job = Job::new()
        .add(Record {
            level: Level::Info,
            message: "起動".into(),
        })
        .add(Record {
            level: Level::Error,
            message: "失敗".into(),
        });
    let running = job.start();
    // job.add(..) はもう書けない：job は start に移動済み（E0382）。
    // Job::new().finish() も書けない：Pending に finish はない（E0599）。
    let state = running.finish();
    println!("{} {state:?}", state.label());
}
