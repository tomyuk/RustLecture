# 第9回 講義テキスト：並行処理と共有状態

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第8回の `logsum` は、引数で渡された複数のファイルを `load_all` で一つずつ順に読んでいました。ファイルが多ければ、読み込みを同時に進めたくなります。今回の問いは「複数の処理を同時に動かすとき、データをどう受け渡すか」です。

Rustの並行処理は、第2回から使ってきた所有権と借用の規則の延長にあります。スレッドへ値を渡すのは所有権の移動で、複数のスレッドから同じ値を読むのは共有参照です。そこに `Send` と `Sync` という二つの trait が加わり、「この型はスレッドをまたいで渡せるか」「共有できるか」をコンパイラが検査します。その結果、データ競合（同じメモリへの同期されない同時アクセス）はコンパイルが通った時点で起こらなくなります。

ただし、防げるのはデータ競合までです。デッドロックや、処理の順序に依存する論理的な誤りは、型では防げません。この線引きも今回の内容です。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- スレッドを起動し、`join` で終了と結果（成功・失敗・パニック）を受け取れる。
- `thread::spawn` と `thread::scope` の違いを、借用できるかどうかで説明できる。
- `Send` と `Sync` の意味を、`Rc`・`RefCell`・`Arc`・`Mutex` を例に説明できる。
- 共有状態とメッセージ送信を、目的に応じて選べる。
- rayon の `par_iter` で、順序を保ったままデータ並列に書き換えられる。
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

一つの値を二つのスレッドへ `move` することはできません。一つ目で所有権が移ってしまうからです（[moved_twice.rs](../examples/diagnostics/moved_twice.rs)、E0382）。スレッドごとに別の値を渡すか、第5節の `Arc` で所有を共有します。`thread::spawn` で各スレッドにパスを渡すなら、次の例のように `paths.iter().cloned()` で `PathBuf` を一つずつ複製し、スレッドごとに自分のパスを持たせます。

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

![独立して処理し、入力順に結果をまとめる。入力パスの列：パスのスライスを借用のまま scope へ渡す。スレッドごとのResult：ファイル読取と解析は独立に進む。入力順にjoinしてcollect：最初の失敗を返し、残りはscopeがjoinする](figures/worker-results.png)

図1：配布コードの `load_scoped` の形。各ワーカーはパスを借用し、全ハンドルを入力順に `join` する。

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

一つのデータを分割して並行に処理する、という用途では `thread::scope` が最も素直な書き方です。`Arc` を使う必要もありません。今回の `logsum` の `batch::load_scoped` も、この形でファイルごとにスレッドを立てます。

```rust
pub fn load_scoped(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError> {
    thread::scope(|scope| {
        // 先に全スレッドを立ててから join する。立てるたびに join すると順次実行と変わらない
        let handles: Vec<_> = paths
            .iter()
            // path は &PathBuf。policy は Copy なので move で各スレッドへ複製される
            .map(|path| scope.spawn(move || load(path, policy)))
            .collect();
        handles
            .into_iter()
            // join の Err はスレッドの panic。握りつぶさず呼び出し元へ伝え直す
            .map(|handle| handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect() // Result<Vec<_>, _> へ。入力順で最初の Err を返す
    })
}
```

ここでの `move` は `path`（`&PathBuf`、つまり参照そのもの）と `policy` をクロージャへ移すためのものです。参照を移しても、指している `PathBuf` の持ち主は呼び出し元の `paths` のままです。

## 4. `Send` と `Sync`

スレッドをまたいで値を扱えるかどうかは、二つの trait で決まります。どちらもメソッドを持たない目印の trait（マーカートレイト）で、コンパイラが型の構成から自動で実装します。

![Sendは値の所有権を別のスレッドへ移してよいこと、Syncは共有参照を複数のスレッドで同時に持ってよいこと。StringやArc<Mutex<T>>は両方を満たす。Rcはどちらも満たさない。RefCellやCellはSendだがSyncではない。](figures/send-sync.png)

図2：`thread::spawn` に渡すクロージャは `Send` が必要。共有するなら `Arc`、変更も共有するなら `Arc<Mutex<T>>`。

![Send と Syncの表（列：trait・意味・実装しない代表例）](figures/tables/table-02.png)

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

![共有状態：Arc と Mutexの表（列：役割・単一スレッド・複数スレッド）](figures/tables/table-03.png)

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

`lock()` の戻り値が `Result` なのは、ロックを持ったスレッドがパニックすると、そのロックが「汚染（poisoned）」されるからです。中の値が更新の途中で放置されたかもしれない、という印です。`unwrap()` でパニックを連鎖させるか、`Err` を呼び出し元へ返す失敗に変換するかは、呼び出し元が部分的な結果をどう扱うかで決めます。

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

ロックを持っている間、ほかのスレッドは待たされます。ロック中にファイルを読むと、その間ほかのスレッドは何もできません。共有カウンタで件数を集めるなら、ファイルの読み込みと解析はロックの外で行い、加算だけをロックの中で行います。

![lockを呼ぶとMutexGuardが返り、ガードが生きている間ほかのスレッドは待つ。ガードがスコープを抜けて破棄されると、ロックが外れる。ファイルの読み込みはロックの外で行い、結果を足すときだけロックを取る。](figures/mutex-guard.png)

図3：ロックを持つのは、共有の値に触れる間だけにする。時間のかかる処理はガードを作る前に済ませる。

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

図4：同じ集計を、共有したカウンタへの加算と、結果の送信の二通りで書く。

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

![メッセージ：チャネルで結果を送るの表（列：観点・共有状態（Arc<Mutex<T>>）・メッセージ（mpsc））](figures/tables/table-04.png)

## 8. スレッド数を制限する

配布コードの `load_scoped` は、ファイル一つにスレッドを一つ起動します。ファイルが千個あればスレッドも千本で、OSの資源を使い切るおそれがあります。事後課題のテスト `many_files_scoped` は64個で動くことを確かめていますが、上限は決めていません。上限をどう設計するかは本回の設計課題です。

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

実務では、このプールを自分で書くより、データ並列のライブラリ rayon を使うことが多いでしょう。`logsum` の `batch::load_rayon` は、本体が一行です。

```rust
use rayon::prelude::*; // par_iter などを使えるようにする trait 群

pub fn load_rayon(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError> {
    // iter を par_iter に変えるだけ。要素の処理がプールのスレッドに分配される
    paths.par_iter().map(|path| load(path, policy)).collect()
}
```

`Cargo.toml` には `rayon = "=1.12.0"` を足します。rayon は最初に使われたときに、論理CPUの数だけスレッドを持つプールを一つ作り、以後はそれを使い回します。ファイルが千個でもスレッドは千本になりません。`par_iter` の `collect` は、処理が終わった順ではなく入力の順で結果を並べます。`Result` へ `collect` した場合は、入力順で最初の `Err` が返ります。

rayon は仕事を「盗み合う」（work stealing）方式で、空いたスレッドが他のスレッドの残りの仕事を取りに行きます。上の自前のプールと違い、仕事の配り方を書く必要がありません。その代わり、クロージャには `Fn + Send + Sync` が求められます。複数のスレッドが同じクロージャを同時に呼ぶからです。クロージャの中から外の `Vec` に `push` しようとすると、`&mut` を共有することになりコンパイルが通りません。結果は `collect` か `reduce` で集めます。

Pythonの `concurrent.futures.ThreadPoolExecutor.map` や、Javaの `parallelStream()` に相当します。Javaの `parallelStream().forEach` は順序を保証しませんが、`collect` は保ちます。rayon も同じで、`for_each` は順序を保証せず、`collect` は保ちます。

<!-- compare -->
```python
from concurrent.futures import ThreadPoolExecutor

def count_lines(text):
    return len(text.splitlines())

files = ["INFO|a\nERROR|b", "WARN|c", "ERROR|d\nERROR|e\nINFO|f"]
with ThreadPoolExecutor(max_workers=3) as pool:
    print(list(pool.map(count_lines, files)))  # map は入力順で返す
```

なお、ファイルの読み込みのようにI/Oを待つ時間が長い処理では、スレッドを増やしても速くなるとは限りません。ディスクが一つなら、読み込みはそこで順番待ちになります。この講座では速度を測っていないので、並行化を「速くなる」とは書いていません。I/O待ちを多数さばく方法は、次回の非同期処理で扱います。

## 9. 失敗とパニックを取りこぼさない

並行処理の失敗には三種類あります。仕事そのものの失敗（ファイルがない）、スレッドのパニック、そして起動の上限です。

`join` の結果は二重の `Result` になります。外側の `Ok`/`Err` がスレッドの終わり方（正常終了かパニックか）、内側が仕事の結果です。

![エラーを見付けても、終了管理を続ける。一部のワーカーが失敗：collect が入力順で最初の Err を選ぶ。残りのハンドル：scope の終わりで必ず join される。呼び出し元へ返す：Err。部分結果を成功とはしない](figures/drain-before-return.png)

図5：失敗を見付けても、残りのハンドルをすべて `join` してから `Err` を返す。

`thread::spawn` で立てたスレッドの場合、失敗を見つけた時点で `return` すると、残りのスレッドは誰にも待たれないまま動き続けます（`JoinHandle` を落としてもスレッドは止まりません）。次の例のように、最初の失敗を覚えたうえで、残りのスレッドもすべて `join` します。`load_scoped` は `collect` が最初の `Err` で止まりますが、`thread::scope` が閉じる前に残りのスレッドを必ず `join` するので、同じ保証が得られます。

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

一つでも失敗したら、部分的な結果を成功として返さない、というのが今回の契約です。テストの `first_failure_in_input_order` は、2番目（存在しない）と4番目（不正な行）の両方が失敗するとき、先に並んでいる2番目の失敗が返ることを確かめます。どのスレッドが先に終わったかに関係なく、同じ失敗が返ります。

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

完成例は [solutions/reference/src/batch.rs](../solutions/reference/src/batch.rs) にあります。第8回の `logsum` に `batch` module と `--mode` 引数が加わりました。

![配布コードを読むの表（列：関数・方式・結果の順序・失敗の扱い）](figures/tables/table-05.png)

三つとも `Result<Vec<Parsed>, _>` を返し、`app::merge` と `app::report` は第8回のままです。読み込みの方式を差し替えても、出力の側は変わりません。テスト `cli_modes_print_same_report` は、三つのモードの標準出力が一致することをバイナリの外から確かめます。

`app.rs` の分岐は次のとおりです。

```rust
pub fn load_all(args: &Args) -> anyhow::Result<Vec<Parsed>> {
    match args.mode {
        Mode::Sequential => load_sequential(args),
        // 並行版は LoadError を返す。anyhow の文脈を付けて、順次版と同じ型にそろえる
        Mode::Scoped => load_scoped(&args.paths, args.policy()).context("集計に失敗しました"),
        Mode::Rayon => load_rayon(&args.paths, args.policy()).context("集計に失敗しました"),
    }
}
```

`load_scoped` でよくある誤りは、`map` の中で `spawn` と `join` を続けて書くことです。`.map(|path| scope.spawn(..).join())` とすると、一つ起動して終わるまで待つ繰り返しになり、結果は正しいまま逐次処理と同じになります。テストではこの誤りを見つけられないので、レビューで確かめます。

`load_rayon` でよくある誤りは、結果を `Mutex<Vec<_>>` に `push` して集めることです。コンパイルは通り、件数も合いますが、順序がスレッドの終了順になります。テスト `rayon_keeps_input_order` がこれを見つけます。

```sh
cargo run --locked --manifest-path lectures/09-concurrency/examples/demo/Cargo.toml -- shared/data/sample.log --mode rayon
cargo run --locked --manifest-path lectures/09-concurrency/examples/demo/Cargo.toml --bin rayon_paths
```

一行目の出力は、`--mode` を変えても同じです。

```text
files=1 INFO=2 WARN=1 ERROR=1 rejected=0
   1 再試行
   1 接続失敗
```

動作例には、本文の節に対応する実行プログラムが五つあります。

![配布コードを読むの表（列：プログラム・対応する節・内容）](figures/tables/table-06.png)

表で参照しているもの：[scoped](../examples/demo/src/bin/scoped.rs)、[rc_vs_arc](../examples/demo/src/bin/rc_vs_arc.rs)、[atomic_rwlock](../examples/demo/src/bin/atomic_rwlock.rs)、[worker_pool](../examples/demo/src/bin/worker_pool.rs)、[rayon_paths](../examples/demo/src/bin/rayon_paths.rs)

## 13. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。入力は `tests/fixtures/` の `app.log`（6件）、`second.log`（2件）、`broken.log`（2件と不正な1行）です。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-07.png)

テストは結果の値を確かめます。並行に動いたかどうか、ロックの範囲が狭いかどうかは、テストからは見えません。これらはコードを読んで説明する項目として、提出物に含めます。

## 14. 演習・事後課題・設計課題

授業内の演習は この回の最後の[演習問題](#演習問題)にあります。対象は `src/batch.rs` の `load_scoped` と `load_rayon` の二つで、`--mode` の分岐を含む `app.rs`・`cli.rs` は配布済みです。`starter` の初期状態では、`cargo check` は成功し、`cargo test --test requirements` は0件成功・6件失敗・4件保留になります。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。前回までの回帰テストはすべて成功します。

```sh
cd lectures/09-concurrency/exercises/starter
cargo test --locked --test requirements scoped_keeps_input_order
```

診断例は四つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-08.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[refcell_shared.rs](../examples/diagnostics/refcell_shared.rs)、[spawn_borrow.rs](../examples/diagnostics/spawn_borrow.rs)、[moved_twice.rs](../examples/diagnostics/moved_twice.rs)

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、残りの4件を通したうえで、三つ目の方式としてチャネル版を加えることです。`thread::scope` の中で `mpsc` を使い、各スレッドが `(入力の位置, 結果)` を送り、受信側で入力順に並べ直します。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題では、同時に動くスレッドの数に上限を設ける `--jobs N` を設計します。要求と受け入れ条件だけが与えられ、関数のシグネチャとテストは自分で決めます。手順は [設計課題の説明](#設計課題) にあります。

## 15. まとめと次回

今回の要点は三つです。

- スレッドへ値を渡すのは所有権の移動。借用を渡したいときは `thread::scope`。
- `Send` は「移せる」、`Sync` は「共有参照を渡せる」。`Rc` と `RefCell` は単一スレッド用で、複数スレッドでは `Arc` と `Mutex`（またはアトミック）を使う。
- 型が防ぐのはデータ競合まで。ロックの順番、ロックの範囲、結果の順序は設計で守る。

今回扱わなかったものもあります。`Condvar`、`Barrier`、`OnceLock` と `LazyLock`、メモリ順序（`Ordering`）の詳しい規則、ロックを使わないデータ構造は、発展編の内容です。

次回は非同期処理です。スレッドは一本ごとにOSの資源を使うので、数千の接続を待つような場面には向きません。`async` と `await` は、少ないスレッドで多くの待ちをさばく仕組みです。`logsum` には `--timeout-ms` を加え、遅い入力を待ちすぎない読み込みを tokio で書きます。`tokio::spawn` にも今回と同じ `Send + 'static` の条件が付きます。

## 一次資料

- [The Rust Programming Language 16. Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)：スレッド、チャネル、`Mutex`、`Send` と `Sync`。
- [std::thread::scope](https://doc.rust-lang.org/std/thread/fn.scope.html)：借用を渡せるスコープ付きスレッド。
- [std::marker::Sync](https://doc.rust-lang.org/std/marker/trait.Sync.html)：`T: Sync` と `&T: Send` の関係。
- [std::sync::Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html)：ロックと汚染（poisoning）。
- [std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html)：`channel` と `sync_channel`。
- [The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)：二つの trait の正式な意味。
- [rayon 1.12.0](https://docs.rs/rayon/1.12.0/rayon/)：`par_iter`、`ThreadPoolBuilder`、順序の保証。
- [Rust Atomics and Locks（Mara Bos）](https://marabos.nl/atomics/)：メモリ順序とロックの実装を扱う、発展編向けの資料。

## 演習問題

`logsum` の複数ファイルの読み込みを並行にする。`thread::scope` でファイルごとにスレッドを立てる版と、rayon の `par_iter` で書く版を作り、`--mode` で順次版と切り替えて同じ出力になることを確かめる。

### 実装の契約

`src` の他のmoduleは第8回の完成例と同じで、`--mode` 引数（`cli.rs`）と分岐（`app::load_all`）は配布済み。自分の第8回の解答を使ってもよい。対象は `src/batch.rs` の二つの関数で、`Cargo.toml` には `rayon = "=1.12.0"` が加わっている。

#### load_scoped

`thread::scope` の中で、`paths` の各要素について `scope.spawn` を先にすべて呼んでから、入力順に `join` する。`paths` は借用のまま渡し、`clone` しない。`join` の `Err`（panic）は `resume_unwind` で伝え直し、結果は `Result<Vec<_>, _>` へ `collect` する。

#### load_rayon

`paths.par_iter().map(..).collect()` で書く。`for_each` と `Mutex<Vec<_>>` で集めない。結果は入力順、失敗は入力順で最初のものを返す。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 設計課題

`logsum` に、同時に動かすスレッドの数の上限 `--jobs N` を加える。今の `load_scoped` はファイルの数だけスレッドを立て、`load_rayon` は論理CPUの数のプールを使う。どちらも利用者が上限を決められない。

#### 要求

- `--jobs N` を `--mode scoped` と `--mode rayon` の両方で有効にする。`N` は1以上。省略したときの振る舞いは今と同じにする。
- 上限があっても、結果は入力順、失敗は入力順で最初のものを報告する。
- `--jobs 0` は使い方の誤り（終了コード2）として、ファイルを読む前に断る。
- `--mode sequential` と `--jobs` を同時に指定したときの振る舞いは自分で決め、READMEに書く。

関数のシグネチャ、`N` をどの型で持つか、上限の実現方法（`chunks` で区切って順に `scope` を回す、ワーカー数を固定してチャネルで配る、rayon の `ThreadPoolBuilder` で専用のプールを作る、など）は自分で決める。

#### 受け入れ条件

[design/acceptance.rs](../exercises/design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストはバイナリを外から起動して、標準出力・標準エラー・終了コードだけを確かめる。

```sh
cd lectures/09-concurrency/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

![受け入れ条件の表（列：テスト・確かめる振る舞い）](figures/tables/table-09.png)

加えて、自分で決めたシグネチャに対する単体テストか統合テストを二つ以上書く。そのうち一つは、上限が実際に守られていることを確かめるものにする（たとえば、同時に動いている数を `AtomicUsize` で数え、その最大値が `N` 以下であることを確かめる）。

#### 提出物

- 実装と、受け入れテスト5件・自作テスト2件以上の実行結果。
- 設計メモ（A4一枚程度）：上限の実現方法を二つ以上比べ、選んだ理由。比べる観点は、スレッドの起動回数、遅いファイルが一つあるときの待ち方、`Send`・`'static` の条件、`--mode` ごとのコードの重複。

#### 評価の観点

![評価の観点の表（列：観点・配点・基準）](figures/tables/table-10.png)

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
