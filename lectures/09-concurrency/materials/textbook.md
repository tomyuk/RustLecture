# 第9回 講義テキスト：並行処理と共有状態

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改稿: 2026-12-14 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

これまでのプログラムは、ファイルを一つずつ順に読んでいました。ファイルが多ければ、読み込みを同時に進めたくなります。今回の問いは「複数の処理を同時に動かすとき、データをどう受け渡すか」です。

Rustの並行処理は、第2回から使ってきた所有権と借用の規則の延長にあります。スレッドへ値を渡すのは所有権の移動で、複数のスレッドから同じ値を読むのは共有参照です。そこに `Send` と `Sync` という二つの trait が加わり、「この型はスレッドをまたいで渡せるか」「共有できるか」をコンパイラが検査します。その結果、データ競合（同じメモリへの同期されない同時アクセス）はコンパイルが通った時点で起こらなくなります。

ただし、防げるのはデータ競合までです。デッドロックや、処理の順序に依存する論理的な誤りは、型では防げません。この線引きも今回の内容です。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 最終課題の進捗確認 |
| 15〜40分 | スレッドの起動と終了、`move`、`thread::scope`、`Send` と `Sync` |
| 40〜65分 | `Arc` と `Mutex`、チャネル、`Rc` との違い |
| 65〜105分 | 演習：複数ファイルの並行集計 |
| 105〜120分 | 失敗の扱い、スレッド数の上限、残る競合 |

この回を終えると、次のことができるようになります。

- スレッドを起動し、`join` で終了と結果（成功・失敗・パニック）を受け取れる。
- `thread::spawn` と `thread::scope` の違いを、借用できるかどうかで説明できる。
- `Send` と `Sync` の意味を、`Rc`・`RefCell`・`Arc`・`Mutex` を例に説明できる。
- 共有状態とメッセージ送信を、目的に応じて選べる。
- 型で防げる競合と、防げない競合を区別して説明できる。

## 1. スレッドを起動し、終わりを待つ

`std::thread::spawn` にクロージャを渡すと、新しいOSスレッドでそのクロージャが動きます。戻り値の `JoinHandle<T>` は、そのスレッドの終わりを待つための値です。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    // spawn はすぐに戻る。クロージャは別のスレッドで動き始める
    let handle = thread::spawn(|| {
        let sum: u64 = (1..=1_000).sum();
        sum // クロージャの戻り値が、join の結果になる
    });

    println!("main は待たずに先へ進む");

    // join は終わるまで待ち、Result<T, パニックの中身> を返す
    let sum = handle.join().expect("ワーカーはパニックしない");
    println!("sum = {sum}");
}
```

`join` の戻り値は `Result` です。スレッドの中でパニックが起きると、そのスレッドだけが巻き戻されて終わり、`join` が `Err` を返します。パニックは起動元へ自動では伝わりません。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| -> u32 {
        let lines: Vec<&str> = Vec::new();
        lines[0].len() as u32 // 空の Vec を添字で読むのでパニックする
    });
    match handle.join() {
        Ok(n) => println!("ok: {n}"),
        Err(_) => println!("ワーカーがパニックした。main は動き続ける"),
    }
}
```

（実行すると、標準エラーにパニックのメッセージが出た後で、`main` の行が表示されます。）

`main` が終わると、プロセス全体が終わり、まだ動いているスレッドも止められます。`join` を忘れると、スレッドの仕事が途中で捨てられたり、結果を受け取れなかったりします。

## 2. `move` と `'static`：スレッドへ値を渡す

`thread::spawn` のクロージャには `'static` という条件が付いています。起動したスレッドは、起動元の関数より長く生きるかもしれません。そのため、起動元のローカル変数への参照を持たせることはできません。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let lines = vec!["INFO|a".to_string(), "ERROR|b".to_string()];
    // move を付けると、クロージャが lines の所有権を持って行く
    let handle = thread::spawn(move || lines.len());
    println!("{}", handle.join().unwrap());
    // ここで lines を使うと E0382。所有権はもうスレッドへ移っている
}
```

`move` を付けないと、クロージャは `lines` を借用しようとして E0373 になります（[spawn_borrow.rs](../examples/diagnostics/spawn_borrow.rs)）。

よくある誤解は、`move` を付ければ別スレッドで動くのだと思い込むことです。別スレッドで動かすのは `thread::spawn` です。`move` はクロージャが外の変数を「借用」ではなく「所有」して取り込むという指定で、スレッドとは関係なく、普通のクロージャにも付けられます。

一つの値を二つのスレッドへ `move` することはできません。一つ目で所有権が移ってしまうからです（[moved_twice.rs](../examples/diagnostics/moved_twice.rs)、E0382）。スレッドごとに別の値を渡すか、第5節の `Arc` で所有を共有します。配布コードの `parallel` が `paths.iter().cloned()` で `PathBuf` を一つずつ複製しているのは、スレッドごとに自分のパスを持たせるためです。

<!-- standalone -->
```rust
use std::path::PathBuf;
use std::thread;

fn main() {
    let paths = vec![PathBuf::from("a.log"), PathBuf::from("b.log")];
    let handles: Vec<_> = paths
        .iter()
        .cloned() // &PathBuf を PathBuf に複製する
        .map(|path| thread::spawn(move || path.display().to_string()))
        .collect(); // ここで全スレッドを起動しきる
    for handle in handles {
        println!("{}", handle.join().unwrap());
    }
    println!("元の paths も使える: {}", paths.len());
}
```

![独立して処理し、入力順に結果をまとめる。入力パスの列：最大32個。各ワーカーがパスを所有。スレッドごとのResult：ファイル読取と解析は独立に進む。全ハンドルをjoin：入力順で統合し、失敗も返す](figures/worker-results.png)

図1：配布コードの `parallel` の形。各ワーカーが自分のパスを所有し、全ハンドルを入力順に `join` する。

`collect` の位置にも意味があります。`map` だけでは何も起動しません。イテレータは遅延評価なので、`for handle in paths.iter().map(spawn)` と書いて中で `join` すると、「一つ起動して終わるまで待つ」の繰り返しになり、逐次処理と同じになります。

## 3. `thread::scope`：借用をスレッドへ渡す

`'static` の条件は「スレッドが起動元より長く生きるかもしれない」ことから来ていました。それなら、スレッドが必ず先に終わると保証できれば、借用を渡せるはずです。`std::thread::scope` がその保証を与えます。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let lines = vec!["INFO|起動", "ERROR|失敗", "WARN|注意", "ERROR|再試行"];
    let (front, back) = lines.split_at(2); // どちらも lines への借用

    // scope の閉じ括弧で、中で起動したスレッドはすべて join される
    let total = thread::scope(|s| {
        let a = s.spawn(|| front.iter().filter(|l| l.starts_with("ERROR")).count());
        let b = s.spawn(|| back.iter().filter(|l| l.starts_with("ERROR")).count());
        a.join().unwrap() + b.join().unwrap()
    });

    println!("errors = {total}");
    println!("lines はまだ使える: {}", lines.len());
}
```

`move` も `clone` もなく、`front` と `back` をそのまま借用しています。`scope` から戻った時点ですべてのスレッドが終わっているので、借用が `lines` より長く残ることはありません。

一つのデータを分割して並行に処理する、という用途では `thread::scope` が最も素直な書き方です。`Arc` を使う必要もありません。配布コードの `parallel` は、事前課題との対応のために `spawn` で書いてあります。`scope` で書き直すのは設計課題の一つです。

## 4. `Send` と `Sync`

スレッドをまたいで値を扱えるかどうかは、二つの trait で決まります。どちらもメソッドを持たない目印の trait（マーカートレイト）で、コンパイラが型の構成から自動で実装します。

| trait | 意味 | 実装しない代表例 |
| --- | --- | --- |
| `Send` | 値の所有権を別のスレッドへ移してよい | `Rc<T>` |
| `Sync` | `&T` を複数のスレッドで同時に持ってよい | `Cell<T>`、`RefCell<T>`、`Rc<T>` |

二つの関係は、「`T: Sync` であることと、`&T: Send` であることは同じ」と定義されています。共有参照をほかのスレッドへ渡せる、というのが `Sync` の中身です。

`thread::spawn` は、クロージャとその戻り値に `Send + 'static` を要求します。`Rc` を `move` で渡すと E0277 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。

<!-- standalone -->
```rust
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

fn main() {
    let local = Rc::new(5);
    let alias = Rc::clone(&local); // 参照カウントを非原子的に +1
    println!("Rc: {} owners", Rc::strong_count(&alias));
    // thread::spawn(move || println!("{alias}")); // E0277: Rc<i32> cannot be sent

    let shared = Arc::new(5);
    let other = Arc::clone(&shared); // 参照カウントを原子的に +1
    let handle = thread::spawn(move || *other * 2);
    println!("Arc: {}", handle.join().unwrap());
}
```

`Rc` が `Send` でない理由は、参照カウントの増減が普通の整数演算だからです。二つのスレッドが同時に `clone` すると、片方の加算が失われて、まだ使われている値が解放されるおそれがあります。`Arc`（Atomically Reference Counted）はカウントを原子的な命令で増減するので、少し遅い代わりにスレッド間で使えます。

`RefCell` は、借用の規則を実行時に検査する型でした。その検査に使うカウンタも非原子的なので、`RefCell` は `Sync` ではありません。`thread::scope` で `&RefCell` を二つのスレッドへ渡すと E0277 になります（[refcell_shared.rs](../examples/diagnostics/refcell_shared.rs)）。

自分で定義した構造体も、フィールドがすべて `Send` なら `Send`、すべて `Sync` なら `Sync` になります。構造体に `Rc` のフィールドを一つ足すと、その構造体はスレッドへ渡せなくなります。エラーメッセージは、どのフィールドが原因かを「within `Record`, the trait `Send` is not implemented for `Rc<..>`」の形で示します。

## 5. 共有状態：`Arc` と `Mutex`

複数のスレッドが同じ値を書き換えたいときは、二つの役割を組み合わせます。

- `Arc<T>`：値の所有者を複数にする。最後の所有者が落ちたときに解放する。
- `Mutex<T>`：中の値に、同時に一つのスレッドだけが触れるようにする。

単一スレッドで使っていた `Rc<RefCell<T>>` と、役割が一対一で対応します。

| 役割 | 単一スレッド | 複数スレッド |
| --- | --- | --- |
| 所有を共有する | `Rc<T>` | `Arc<T>` |
| 共有したまま変更する | `RefCell<T>`（`borrow_mut`） | `Mutex<T>`（`lock`） |
| 規則に違反したとき | `borrow_mut` がパニック | `lock` が待つ |
| 整数一つだけなら | `Cell<usize>` | `AtomicUsize` |

<!-- standalone -->
```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let count = Arc::new(Mutex::new(0_usize));
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let count = Arc::clone(&count); // 所有者を一つ増やしてスレッドへ渡す
            thread::spawn(move || {
                let found = (i + 1) * 10; // ロックの外で重い処理をする想定
                let mut total = count.lock().unwrap(); // MutexGuard<usize>
                *total += found;
                // total がここで drop され、ロックが外れる
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("total = {}", count.lock().unwrap()); // 10+20+30+40 = 100
}
```

`lock()` が返す `MutexGuard` は、ロックを持っていることを表す値です。ガードが生きている間だけ中身に触れられ、ガードが `drop` されるとロックが外れます。ロックを外し忘れる、という誤りが構造上起こりません。JavaやPythonで `unlock` や `release` を `finally` に書く必要があったものを、所有権の終わり（`drop`）が肩代わりしています。

`lock()` の戻り値が `Result` なのは、ロックを持ったスレッドがパニックすると、そのロックが「汚染（poisoned）」されるからです。中の値が更新の途中で放置されたかもしれない、という印です。配布コードの `shared_count` は、これを `"poisoned"` という失敗に変換しています。

Javaの `Mutex` に相当するのは `synchronized` や `ReentrantLock` ですが、守られる値とロックは別々の変数です。ロックを取らずにフィールドへ触っても、コンパイラは止めません。

<!-- compare -->
```java
class Main {
    static int unsafeCount = 0;
    static int safeCount = 0;
    static final Object lock = new Object();

    public static void main(String[] args) throws InterruptedException {
        Runnable work = () -> {
            for (int i = 0; i < 100_000; i++) {
                unsafeCount++; // 同期なし。コンパイルは通る
                synchronized (lock) { safeCount++; }
            }
        };
        Thread a = new Thread(work), b = new Thread(work);
        a.start(); b.start(); a.join(); b.join();
        System.out.println("safe=" + safeCount + " unsafe<=200000: " + (unsafeCount <= 200_000));
    }
}
```

`unsafeCount` は実行するたびに 200000 より小さい値になりえます。Rustで `static mut` や共有参照越しに同じことを書こうとすると、`unsafe` を使わない限りコンパイルが通りません。この講座の全クレートは `unsafe_code = "forbid"` なので、そもそも書けません。

## 6. ロックの範囲、デッドロック、`RwLock` とアトミック

ロックを持っている間、ほかのスレッドは待たされます。ロック中にファイルを読むと、その間ほかのスレッドは何もできません。`shared_count` が `load_records` をロックの外で呼び、加算だけをロックの中で行っているのはこのためです。

ガードの寿命は、変数に束縛するかどうかで変わります。

<!-- standalone -->
```rust
use std::sync::Mutex;

fn main() {
    let queue = Mutex::new(vec![1, 2, 3]);

    // 式の中で一時的に使ったガードは、その文の終わりで drop される
    let first = queue.lock().unwrap().first().copied();
    println!("{first:?}");

    // 変数に束縛したガードは、ブロックの終わりまで生きる
    {
        let mut guard = queue.lock().unwrap();
        guard.push(4);
    } // ここでロックが外れる

    // 明示的に早く外したいときは drop を呼ぶ
    let mut guard = queue.lock().unwrap();
    guard.retain(|n| n % 2 == 0);
    drop(guard);

    println!("{:?}", queue.lock().unwrap());
}
```

二つのロックを使うときは、取る順番に注意が要ります。スレッドAが `a` を持って `b` を待ち、スレッドBが `b` を持って `a` を待つと、どちらも永久に進みません。これがデッドロックで、型の検査では防げません。対策は、全員が同じ順番でロックを取ると決めることです。

<!-- standalone -->
```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let errors = Mutex::new(0);
    let warnings = Mutex::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                // どのスレッドも errors → warnings の順で取る。逆順で取るスレッドがあると止まりうる
                let mut e = errors.lock().unwrap();
                let mut w = warnings.lock().unwrap();
                *e += 1;
                *w += 2;
            });
        }
    });
    println!("{} {}", errors.lock().unwrap(), warnings.lock().unwrap());
}
```

用途によっては `Mutex` より適した型があります。読むことが多く書くことが少ない値には `RwLock` を使います。読み取りのロックは同時に何本でも取れて、書き込みのロックは一本だけです。整数一つを数えるだけなら、ロックの要らない `AtomicUsize` で足ります。

<!-- standalone -->
```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let lines = ["ERROR|a", "INFO|b", "ERROR|c", "ERROR|d"];
    let errors = AtomicUsize::new(0);
    thread::scope(|s| {
        for chunk in lines.chunks(2) {
            let errors = &errors; // AtomicUsize は Sync なので、借用を渡せる
            s.spawn(move || {
                let n = chunk.iter().filter(|l| l.starts_with("ERROR")).count();
                // 独立したカウンタには Relaxed で足りる
                errors.fetch_add(n, Ordering::Relaxed);
            });
        }
    });
    println!("errors = {}", errors.load(Ordering::Relaxed));
}
```

`Ordering` は、その操作の前後にあるほかのメモリ操作との順序をどこまで保証するかの指定です。独立したカウンタなら `Relaxed`、ある値を書いたことを旗で知らせるなら `Release` と `Acquire` の組を使います。詳しい規則は発展編の内容で、迷ったら `Mutex` を使うのが安全です。動作例の [atomic_rwlock](../examples/demo/src/bin/atomic_rwlock.rs) で `RwLock` と並べて動かせます。

## 7. メッセージ：チャネルで結果を送る

共有状態の代わりに、各スレッドが自分の結果を「送る」方式もあります。`std::sync::mpsc::channel` は、送信側 `Sender` と受信側 `Receiver` の組を作ります。mpsc は multiple producer, single consumer の略で、送信側は複製でき、受信側は一つです。

![どこで合計を更新するかを比較する。Arc<Mutex<usize>>：各ワーカーが短いロックで加算。mpscチャネル：各ワーカーは件数を送信する。受信側：一箇所で合計。全送信者の終了も管理](figures/shared-or-channel.png)

図2：同じ集計を、共有したカウンタへの加算と、結果の送信の二通りで書く。

<!-- standalone -->
```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let files = vec!["INFO|a\nERROR|b", "WARN|c", "ERROR|d\nERROR|e\nINFO|f"];
    let (tx, rx) = mpsc::channel();
    for (index, text) in files.into_iter().enumerate() {
        let tx = tx.clone(); // スレッドごとに送信側を複製する
        thread::spawn(move || {
            let count = text.lines().count();
            tx.send((index, count)).unwrap(); // 値の所有権ごと送る
        });
    }
    drop(tx); // 手元の送信側を落とさないと、下の for が終わらない

    // 全送信側が drop されると、rx の反復が終わる
    let mut results: Vec<_> = rx.iter().collect();
    results.sort(); // 届く順はスレッドの終了順。入力順に並べ直す
    println!("{results:?}");
}
```

チャネルで送った値は所有権ごと移るので、送った後の値に送信側は触れません。共有もロックも要らないのが、この方式の利点です。Goの「メモリを共有して通信するのではなく、通信によってメモリを共有する」という考え方と同じです。

よくある誤りは `drop(tx)` を忘れることです。`for result in rx` は、送信側がすべて落ちるまで「まだ届くかもしれない」と待ち続けます。元の `tx` を `main` が持ったままだと、全スレッドが終わってもループが終わらず、プログラムが止まって見えます。

`mpsc::channel` は送信側が待たされない（上限のない）チャネルです。受信が追いつかないと、メモリにいくらでも溜まります。`mpsc::sync_channel(n)` は容量 `n` の上限付きチャネルで、満杯になると送信側が待ちます。生産が速く消費が遅い場面では、上限付きにしておくと溜まりすぎを防げます。

<!-- standalone -->
```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    // 容量 2。受信側が取り出すまで、3 つ目の send は待たされる
    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    let producer = thread::spawn(move || {
        for n in 1..=5 {
            tx.send(n).unwrap();
        }
    });
    let received: Vec<u32> = rx.iter().collect();
    producer.join().unwrap();
    println!("{received:?}");
}
```

| 観点 | 共有状態（`Arc<Mutex<T>>`） | メッセージ（`mpsc`） |
| --- | --- | --- |
| データの持ち主 | 全スレッドで一つを共有 | 送るたびに受信側へ移る |
| 待ちが起きる場所 | `lock` | 受信（上限付きなら送信も） |
| 結果の順序 | 加算の順は不定、合計は同じ | 届く順は不定、並べ直しが要る |
| 向いている場面 | 一つの集計表を更新し続ける | 独立した結果を集める |

## 8. スレッド数を制限する

配布コードの `parallel` は、ファイル一つにスレッドを一つ起動します。ファイルが千個あればスレッドも千本で、OSの資源を使い切るおそれがあります。`MAX_FILES` で33個以上を断っているのは、その単純な防御です。

数が多いときは、スレッドの本数を固定し、仕事をチャネルで配る「ワーカープール」にします。

<!-- standalone -->
```rust
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

fn main() {
    let (job_tx, job_rx) = mpsc::channel::<u32>();
    // Receiver は一つしかないので、ワーカーで分け合うために Arc<Mutex<_>> で包む
    let job_rx = Arc::new(Mutex::new(job_rx));
    let (result_tx, result_rx) = mpsc::channel();

    let workers: Vec<_> = (0..3)
        .map(|_| {
            let job_rx = Arc::clone(&job_rx);
            let result_tx = result_tx.clone();
            thread::spawn(move || {
                loop {
                    // let 文の終わりでガードが drop される。ロックは recv の間だけ
                    let job = job_rx.lock().unwrap().recv();
                    let Ok(n) = job else { break };
                    result_tx.send(n * n).unwrap();
                }
            })
        })
        .collect();
    drop(result_tx);

    for n in 1..=10 {
        job_tx.send(n).unwrap();
    }
    drop(job_tx); // 仕事の送信を閉じると、各ワーカーの recv が Err になって終わる

    let total: u32 = result_rx.iter().sum();
    for worker in workers {
        worker.join().unwrap();
    }
    println!("sum of squares = {total}"); // 385
}
```

受信を `let job = ...;` という独立した文に分けているのには理由があります。`while let Ok(n) = job_rx.lock().unwrap().recv() { ... }` と書くと、条件式の中で作られたガードはループ本体の終わりまで生き続けます。本体を処理している間もロックが外れず、ほかのワーカーは仕事を受け取れません。結果は正しいまま逐次処理と同じ速さになるので、テストでは気付けない誤りです。動作例の [worker_pool](../examples/demo/src/bin/worker_pool.rs) は、これに結果の並べ直しを加えたものです。

実務では、このプールを自分で書くより、データ並列のライブラリ rayon を使うことが多いでしょう。`paths.par_iter().map(load_records).collect()` のように、イテレータの `iter` を `par_iter` に変えるだけで、CPUの数に合わせたスレッドで処理します。この講座では外部クレートを演習に使わないので、紹介にとどめます。

なお、ファイルの読み込みのようにI/Oを待つ時間が長い処理では、スレッドを増やしても速くなるとは限りません。ディスクが一つなら、読み込みはそこで順番待ちになります。この講座では速度を測っていないので、並行化を「速くなる」とは書いていません。I/O待ちを多数さばく方法は、次回の非同期処理で扱います。

## 9. 失敗とパニックを取りこぼさない

並行処理の失敗には三種類あります。仕事そのものの失敗（ファイルがない）、スレッドのパニック、そして起動の上限です。

`join` の結果は二重の `Result` になります。外側の `Ok`/`Err` がスレッドの終わり方（正常終了かパニックか）、内側が仕事の結果です。

![エラーを見付けても、終了管理を続ける。一部のワーカーが失敗：最初の失敗を記録する。残りのハンドル：すべてjoinして終了を観測する。呼び出し元へ返す：Err。部分結果を成功とはしない](figures/drain-before-return.png)

図3：失敗を見付けても、残りのハンドルをすべて `join` してから `Err` を返す。

`parallel` は、最初の失敗を覚えたうえで、残りのスレッドもすべて `join` します。失敗を見つけた時点で `return` すると、残りのスレッドは誰にも待たれないまま動き続けます（`JoinHandle` を落としてもスレッドは止まりません）。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let inputs = ["10", "x", "30", "y"];
    let handles: Vec<_> = inputs
        .iter()
        .map(|s| {
            let s = s.to_string();
            thread::spawn(move || s.parse::<u32>())
        })
        .collect();

    let mut sum = 0;
    let mut first_failure = None;
    for (index, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok(n)) => sum += n,
            Ok(Err(e)) => {
                // 最初の失敗だけを残し、残りの join は続ける
                first_failure.get_or_insert((index, e));
            }
            Err(_) => println!("worker {index} panicked"),
        }
    }
    match first_failure {
        Some((index, e)) => println!("失敗: index={index} {e}"),
        None => println!("sum = {sum}"),
    }
}
```

一つでも失敗したら、部分的な結果を成功として返さない、というのが今回の契約です。テストの `invalid_input` は、三つ目のファイルが不正なときに `Load { index: 2, .. }` が返ることを確かめます。

## 10. Python・Rubyのスレッドとの違い

PythonとRubyの標準的な実装（CPython、CRuby）には、インタプリタ全体に一つのロック（GIL、GVL）があります。スレッドを増やしても、Pythonのコードを同時に実行するのは一本だけです。その代わり、リストへの `append` のような単一の操作は途中で割り込まれません。

<!-- compare -->
```python
import threading

count = 0
lock = threading.Lock()


def work() -> None:
    global count
    for _ in range(10_000):
        with lock:  # ロックで守る値と、ロックそのものは別の変数
            count += 1


threads = [threading.Thread(target=work) for _ in range(4)]
for t in threads:
    t.start()
for t in threads:
    t.join()
print(count)
```

`count += 1` は読み込み・加算・書き込みの三つの操作なので、GILがあってもロックなしでは値が失われえます。`with lock` を書き忘れても、Pythonは何も言いません。CPython 3.13 からはGILを外したビルドも選べるようになり、この差はさらに大きくなります。

RubyではスレッドとQueueを組み合わせて、チャネルと同じ形を書けます。

<!-- compare -->
```ruby
queue = Queue.new
threads = ["INFO|a\nERROR|b", "WARN|c"].each_with_index.map do |text, index|
  Thread.new { queue << [index, text.lines.size] }
end
threads.each(&:join)
results = []
results << queue.pop until queue.empty?
p results.sort
```

RustのGILにあたるものはありません。スレッドは本当に同時に動きます。その代わりに、同時に動いても安全かどうかを `Send` と `Sync` で検査しています。

## 11. 型が防ぐもの、防がないもの

Rustが型で防ぐのはデータ競合です。同期のない同時アクセスは、`unsafe` なしには書けません。一方、次のような誤りは型では防げません。

- デッドロック（第6節）。
- 確認と実行の間に、ほかのスレッドが割り込むこと（check-then-act）。
- 結果の順序を前提にしてしまうこと（第7節の並べ直し忘れ）。

<!-- standalone -->
```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let stock = Mutex::new(1); // 在庫 1 個

    thread::scope(|s| {
        for name in ["A", "B"] {
            let stock = &stock;
            s.spawn(move || {
                // 確認と更新を一つのロックの中で行う。
                // 「lock して確認 → unlock → lock して減らす」と分けると、
                // 二人とも在庫ありと判断して、在庫が -1 になりうる
                let mut n = stock.lock().unwrap();
                if *n > 0 {
                    *n -= 1;
                    println!("{name}: 確保");
                } else {
                    println!("{name}: 在庫なし");
                }
            });
        }
    });
    println!("残り {}", stock.lock().unwrap());
}
```

ロックを二回に分けても、コンパイルは通ります。それぞれのアクセスは正しく同期されているからです。ロックの範囲が「意味のある一まとまりの操作」を覆っているかどうかは、設計の問題として人が決めます。

## 12. 配布コードを読む

完成例は [solutions/reference/src/lib.rs](../solutions/reference/src/lib.rs) にあります。

| 関数 | 方式 | 結果の順序 | 失敗の扱い |
| --- | --- | --- | --- |
| `parallel` | ファイルごとに `spawn`、入力順に `join` | 入力順 | 最初の失敗を `BatchError` で返す。残りも `join` する |
| `shared_count` | `Arc<Mutex<usize>>` へ加算 | 合計のみ | 最初の失敗を `String` で返す |
| `channel_count` | `mpsc` で件数を送信 | 合計のみ | 受信した失敗と、`join` で見つけたパニック |

`parallel` でよくある誤りは、`?` で早く戻ることです。`handle.join().unwrap()?` のように書くと、最初の失敗で残りのハンドルが落とされます。テストは通りますが、契約の「全ハンドルを入力順に join する」を満たしません。

`shared_count` でよくある誤りは、ロックを取ってからファイルを読むことです。結果は正しいままですが、ロック中は他のスレッドが加算できず、並行に読む意味がなくなります。テストではこの誤りを見つけられないので、レビューで確かめます。

```sh
cargo run --locked --manifest-path lectures/09-concurrency/examples/demo/Cargo.toml -- shared/data/sample.log shared/data/sample.log
cargo run --locked --manifest-path lectures/09-concurrency/examples/demo/Cargo.toml --bin scoped
```

動作例には、本文の節に対応する実行プログラムが四つあります。

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [scoped](../examples/demo/src/bin/scoped.rs) | 3 | `thread::scope` で借用を分けて渡す |
| [rc_vs_arc](../examples/demo/src/bin/rc_vs_arc.rs) | 4〜5 | `Rc<RefCell>` と `Arc<Mutex>` で同じカウンタ |
| [atomic_rwlock](../examples/demo/src/bin/atomic_rwlock.rs) | 6 | `AtomicUsize` と `RwLock` |
| [worker_pool](../examples/demo/src/bin/worker_pool.rs) | 8 | 本数を固定したワーカーと、結果の並べ直し |

## 13. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `empty_batch` | 入力なしで空の結果 | 空のときにスレッドを待ち続ける | 授業内 |
| `all_records` | 全ファイルの件数を集める | 一部のスレッドを `join` しない | 授業内 |
| `input_order` | 結果が入力順 | 終わった順につなげる | 授業内 |
| `missing_input` | 存在しないファイルで `Load { index: 0 }` | 失敗を握りつぶす | 授業内 |
| `invalid_input` | 3番目の不正で `Load { index: 2 }` | 失敗の位置を取り違える | 授業内 |
| `bounded_workers` | 33個で `TooManyFiles` | 上限を検査せずに起動する | 授業内 |
| `shared_success` | 共有カウンタで3件 | ロックの中で加算しない | 事後課題 |
| `same_as_channel` | 共有方式とチャネル方式が一致 | 二方式で集計がずれる | 事後課題 |
| `shared_failure` | 存在しないファイルで `Err` | 失敗したスレッドを数えずに成功を返す | 事後課題 |
| `shared_empty` | 入力なしで0 | 空のときにロック済みの値を読めない | 事後課題 |

テストは結果の値を確かめます。並行に動いたかどうか、ロックの範囲が狭いかどうかは、テストからは見えません。これらはコードを読んで説明する項目として、提出物に含めます。

## 14. 演習・事後課題・設計課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。`starter` の初期状態では、`cargo check` は成功し、`cargo test` は0件成功・6件失敗・4件保留になります。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。

```sh
cd lectures/09-concurrency/exercises/starter
cargo test --locked input_order
```

診断例は四つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

| ファイル | 規則 |
| --- | --- |
| [rejected.rs](../examples/diagnostics/rejected.rs) | `Rc` は `Send` でない |
| [refcell_shared.rs](../examples/diagnostics/refcell_shared.rs) | `RefCell` は `Sync` でない |
| [spawn_borrow.rs](../examples/diagnostics/spawn_borrow.rs) | `spawn` のクロージャはローカル変数を借用できない |
| [moved_twice.rs](../examples/diagnostics/moved_twice.rs) | 一つの値を二つのスレッドへ `move` できない |

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は `shared_count` の実装と、一部のファイルが失敗した場合の動作の検証です。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題では、`parallel` を `thread::scope` で書き直します。`paths` を `cloned()` せずに借用のまま渡せるか、`MAX_FILES` の上限をワーカー数の上限に置き換えられるか、の二点を試し、元の版と比べた利点と制約を書きます。手順は [設計課題の説明](../exercises/README.md#設計課題) にあります。

## 15. まとめと次回

今回の要点は三つです。

- スレッドへ値を渡すのは所有権の移動。借用を渡したいときは `thread::scope`。
- `Send` は「移せる」、`Sync` は「共有参照を渡せる」。`Rc` と `RefCell` は単一スレッド用で、複数スレッドでは `Arc` と `Mutex`（またはアトミック）を使う。
- 型が防ぐのはデータ競合まで。ロックの順番、ロックの範囲、結果の順序は設計で守る。

今回扱わなかったものもあります。`Condvar`、`Barrier`、`OnceLock` と `LazyLock`、メモリ順序（`Ordering`）の詳しい規則、ロックを使わないデータ構造は、発展編の内容です。

次回は非同期処理です。スレッドは一本ごとにOSの資源を使うので、数千の接続を待つような場面には向きません。`async` と `await` は、少ないスレッドで多くの待ちをさばく仕組みです。`tokio::spawn` にも今回と同じ `Send + 'static` の条件が付きます。

## 一次資料

- [The Rust Programming Language 16. Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)：スレッド、チャネル、`Mutex`、`Send` と `Sync`。
- [std::thread::scope](https://doc.rust-lang.org/std/thread/fn.scope.html)：借用を渡せるスコープ付きスレッド。
- [std::marker::Sync](https://doc.rust-lang.org/std/marker/trait.Sync.html)：`T: Sync` と `&T: Send` の関係。
- [std::sync::Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html)：ロックと汚染（poisoning）。
- [std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html)：`channel` と `sync_channel`。
- [The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)：二つの trait の正式な意味。
- [Rust Atomics and Locks（Mara Bos）](https://marabos.nl/atomics/)：メモリ順序とロックの実装を扱う、発展編向けの資料。
