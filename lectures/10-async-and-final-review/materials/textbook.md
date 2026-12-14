# 第10回 講義テキスト：非同期処理と総合レビュー

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改稿: 2026-12-14 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md) / [最終成果物の発表](../assignments/final-review.md)

## この回で学ぶこと

第9回では、複数のファイルをスレッドで同時に読みました。スレッドは一本ごとにOSの資源を使うので、数十本なら問題ありませんが、数千の接続の応答を待つような場面には向きません。待っている間のスレッドは、何もせずに資源を抱えているだけだからです。今回の前半の問いは「待ち時間のある処理をどう構成するか」です。

答えの一つが非同期処理です。`async fn` は、途中で「ここで待つ」と宣言して実行を譲れる関数です。譲られた実行は、別の処理を進めるのに使われます。少ないスレッドで多くの待ちをさばけるのはこのためです。PythonのasyncioやJavaScriptの `async`/`await` に慣れていれば、書き方はすぐに読めます。違うのは、Rustの `async fn` は呼んだだけでは何も動かないこと、そして動かす仕組み（ランタイム）を言語が内蔵しておらず、ライブラリとして選ぶことです。この講座では Tokio を使います。

後半は、最終成果物の発表と相互レビューです。第1回から積み上げてきた、所有と借用、型による状態の表現、失敗の扱い、抽象化、並行処理の判断を、自分のコードで説明します。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例のうち `standalone` と印を付けたものは、標準ライブラリだけで単独に実行できます。Tokio を使う例は、動作例のプログラムから抜き出したものです。

| 時間 | 内容 |
| --- | --- |
| 0〜20分 | 非同期処理の考え方、Future とランタイム |
| 20〜45分 | 演習：待ち時間を持つ処理の同時実行とタイムアウト |
| 45〜65分 | キャンセル、`Send + 'static`、ブロッキング処理 |
| 65〜110分 | 最終成果物の発表と相互レビュー |
| 110〜120分 | 理解の確認と今後の学習課題の整理 |

この回を終えると、次のことができるようになります。

- `async fn` を呼ぶと Future ができ、ランタイムが `poll` して初めて動くことを説明できる。
- 順に `await` する場合と、タスクを起動して待ちを重ねる場合の違いを、時間で説明できる。
- `tokio::spawn` が `Send + 'static` を要求する理由を、第9回の `thread::spawn` と対応付けて説明できる。
- タイムアウトとキャンセルが Future の `drop` であり、外へ済ませた作用は巻き戻らないことを説明できる。
- 自分の成果物で非同期化が必要かどうかを判断し、その理由を説明できる。

## 1. 待つ処理と、計算する処理

並行処理が欲しくなる理由は、大きく二つあります。

| 性質 | 例 | 時間の使われ方 | 向いている方式 |
| --- | --- | --- | --- |
| 待ちが長い（I/O待ち） | ネットワークの応答、タイマー、多数のソケット | CPUはほとんど使わず、外の応答を待つ | 非同期（`async`/`await`） |
| 計算が長い（CPU処理） | 大きなファイルの解析、圧縮、集計 | CPUを使い続ける | スレッド（第9回）、rayon |

非同期処理が得意なのは前者です。千の接続が応答を待っているとき、千本のスレッドを作る代わりに、一本のスレッドが「応答が来た接続」だけを順に処理します。逆に、計算が長い処理を `async fn` にしても速くはなりません。計算している間は譲る点（`.await`）がないので、同じスレッドのほかのタスクが止まります。

よくある誤解は、`async` を付ければ処理が並列に（複数のCPUで同時に）動くと思い込むことです。`async` が与えるのは「待っている間に実行を譲る」能力だけです。複数のCPUを使うかどうかは、ランタイムの設定で決まります。この講座の演習は、スレッド一本で動く `current_thread` のランタイムを使います。

## 2. `async fn` を呼ぶと Future ができる

`async fn` の戻り値の型は、書いた型そのものではありません。`async fn value() -> u32` を呼ぶと、「いずれ `u32` を返す Future」という値が返ります。本体はまだ一行も動いていません。

<!-- standalone -->
```rust
use std::future::Future;

async fn value() -> u32 {
    println!("  本体が動いた");
    7
}

// Future を受け取るだけで、動かさない関数
fn describe<F: Future<Output = u32>>(_future: &F) -> &'static str {
    "Future<Output = u32>"
}

fn main() {
    let future = value(); // ここでは何も表示されない
    println!("value() の戻り値は {}", describe(&future));
    println!("Future の大きさ: {} bytes", std::mem::size_of_val(&future));
    drop(future); // 一度も動かさずに捨てた。「本体が動いた」は表示されない
}
```

`let n: u32 = value();` と書くと、`u32` を期待したところに Future があるので E0308 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。値を取り出すには `.await` を付けますが、`.await` は `async fn` や `async` ブロックの中でしか書けません。普通の関数の中で書くと E0728 です（[await_outside_async.rs](../examples/diagnostics/await_outside_async.rs)）。

PythonのコルーチンもRustと同じく、呼んだだけでは動きません。一方、JavaScriptの `async` 関数は呼んだ時点で最初の `await` まで実行され、JavaのCompletableFutureは作った時点で別スレッドで動き始めます。

<!-- compare -->
```python
import asyncio


async def value() -> int:
    print("  本体が動いた")
    return 7


coro = value()  # まだ動かない
print("コルーチンを作った:", type(coro).__name__)
print("結果:", asyncio.run(coro))  # イベントループが動かして初めて実行される
```

<!-- compare -->
```java
import java.util.concurrent.*;

class Main {
    public static void main(String[] args) throws Exception {
        CompletableFuture<Integer> future = CompletableFuture.supplyAsync(() -> {
            System.out.println("  本体が動いた（作った時点で別スレッドが動き始める）");
            return 7;
        });
        System.out.println("結果: " + future.get());
    }
}
```

Rustの Future が遅延評価なのは、第7回のイテレータと同じ設計です。組み立てるだけなら費用がかからず、いつ、どこで動かすかを呼び出し側が決められます。テストの `future_is_lazy` は、Future を作った時点では時間が進まないことを確かめています。

## 3. Future と poll：ランタイムは何をしているか

Future は、標準ライブラリの trait です。

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

ランタイムは Future の `poll` を呼びます。Future は、終わっていれば `Poll::Ready(値)` を、まだなら `Poll::Pending` を返します。`Pending` を返すとき、Future は `cx` に入っている Waker を、「準備ができたら起こしてほしい」と待ち合わせ先（タイマーやソケット）に預けます。起こされたら、ランタイムはもう一度 `poll` します。

![Futureを作ることと、実行することは違う。async fnを呼ぶ：まだ結果ではなくFutureを作る。ランタイムが実行：pollし、待機なら他の処理へ譲る。awaitの結果：完了した値または失敗を受け取る](figures/future-runtime.png)

図1：`async fn` の呼び出しは Future を作るだけ。ランタイムが `poll` を繰り返して、完了した値を取り出す。

最も小さなランタイムは、標準ライブラリだけで書けます。`poll` して、`Pending` ならスレッドを眠らせ、起こされたらまた `poll` する、という繰り返しです。

<!-- standalone -->
```rust
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

// Waker の中身：起こされたら、眠っているスレッドを起こす
struct Unpark(Thread);
impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

// 最小のランタイム：Future を最後まで動かして結果を返す
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future); // poll には Pin<&mut F> が要る
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            println!("  poll した回数: {polls}");
            return value;
        }
        thread::park(); // Pending なら、wake されるまで眠る
    }
}

async fn add(a: u32, b: u32) -> u32 {
    a + b
}

fn main() {
    let sum = block_on(async { add(2, 3).await + add(4, 5).await });
    println!("sum = {sum}");
}
```

`async` の本体には待つ処理がないので、一回の `poll` で終わります。`.await` で待つ処理があると、その時点で `Pending` が返り、本体の残りは次の `poll` に持ち越されます。コンパイラは `async fn` の本体を、「どの `.await` まで進んだか」と「そこで保持している変数」を持つ状態機械（第4回の `enum` のようなもの）に変換します。Future の大きさは、その状態機械の大きさです。

自分自身を `.await` する再帰の `async fn` が E0733 になるのは、この状態機械が自分自身を含むことになり、大きさが決まらないからです（[recursive_async.rs](../examples/diagnostics/recursive_async.rs)）。

再帰を書きたいときは、再帰呼び出しの Future を `Box::pin` でヒープに置きます。箱へのポインタの大きさは決まっているので、状態機械の大きさも決まります。

<!-- standalone -->
```rust
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct Noop;
impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
}

// 待つ処理を含まない Future だけを動かす、最も単純な実行器
fn run<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Noop));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

// 戻り値の型を明示し、再帰呼び出しを Box::pin で包む
fn depth(n: u32) -> Pin<Box<dyn Future<Output = u32>>> {
    Box::pin(async move { if n == 0 { 0 } else { depth(n - 1).await + 1 } })
}

fn main() {
    println!("depth(5) = {}", run(depth(5)));
    // 多くの場合、再帰はループで書き直せる。そのほうが箱も要らない
    let looped = run(async {
        let mut n = 0;
        for _ in 0..5 {
            n += 1;
        }
        n
    });
    println!("loop = {looped}");
}
```

`Pin` は、「この値はもうメモリ上で動かさない」という約束を表す型です。状態機械は、自分の中の変数への参照を持つことがあるので、`poll` を始めた後で移動されると参照が壊れます。`pin!` マクロや `Box::pin` で固定してから `poll` します。普段の `async`/`.await` ではランタイムが扱うので、自分で書くことはまれです。

Tokio は、この `block_on` に、タイマー、ソケットの監視、多数のタスクの順番待ちの管理を加えたものです。

## 4. ランタイムを入口で一つ作る

配布コードの `main` は、Tokio のランタイムを明示的に組み立てています。

```rust
fn main() {
    tokio::runtime::Builder::new_current_thread() // このスレッド一本で全タスクを回す
        .enable_time()                            // sleep と timeout のタイマーを使う
        .build()
        .expect("runtime")
        .block_on(async {                         // 普通の関数から Future を最後まで動かす
            let pair = collect_pair().await.expect("fixed tasks");
            println!("pair={pair:?}");
        });
}
```

Tokio のサンプルでよく見る `#[tokio::main]` は、この数行を生成するマクロです。`async fn main()` に付けると、マルチスレッドのランタイムを作って `block_on` する `main` に書き換わります。この講座の `Cargo.toml` は Tokio の機能を `rt`・`time`・`test-util` だけに絞っていて、マクロの機能（`macros`）とマルチスレッドの機能（`rt-multi-thread`）を有効にしていないので、`Builder` を直接使っています。何が組み立てられているかが見える、という利点もあります。

ランタイムは入口で一つだけ作ります。`async fn` の中でさらにランタイムを作って `block_on` すると、Tokio はパニックします。ライブラリの関数は `async fn` として公開し、どのランタイムで動かすかは利用者（`main`）に任せます。

## 5. 順に待つか、重ねて待つか

二つの待ちを順に `.await` すると、待ち時間は足し算になります。先に二つとも起動しておけば、待ちが重なり、長いほうの時間で済みます。

```rust
// 順に await：一つ目が終わってから二つ目を始める（合計 30ms）
let a = wait_value(3, Duration::from_millis(10)).await;
let b = wait_value(5, Duration::from_millis(20)).await;

// spawn で先に二つとも起動してから待つ（約 20ms）
let first = tokio::spawn(wait_value(3, Duration::from_millis(10)));
let second = tokio::spawn(wait_value(5, Duration::from_millis(20)));
let (a, b) = (first.await.unwrap(), second.await.unwrap());
```

動作例の [overlap](../examples/demo/src/bin/overlap.rs) を実行すると、`sequential: 3+5 in 30ms`、`spawned: 3+5 in 20ms` と表示されます。この時間は仮想時刻で、実際には待っていません（第10節）。

![二つの待機を先に登録して重ねる。タスク0：待機10ms：値3とインデックス0を返す。タスク1：待機20ms：値5とインデックス1を返す。JoinSetで受信：完了順を、結果の位置へ戻す](figures/overlap-waits.png)

図2：配布コードの `collect_pair`。二つのタスクを先に起動し、終わった順に受け取って、添字で入力の順に戻す。

配布コードの `collect_pair` は、`JoinSet` を使っています。`JoinSet` は起動したタスクの集まりで、`join_next` で終わった順に結果を取り出せます。終わる順は入力の順とは限らないので、各タスクの結果に添字を付けて、受け取った側で並べ直します。第9回のチャネルで結果を集めたときと同じ考え方です。

タスクを起動せずに、一つのタスクの中で複数の Future を同時に進める方法もあります。標準ライブラリだけで、二つの Future を交互に `poll` する関数を書くと、仕組みが見えます。

<!-- standalone -->
```rust
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct Unpark(Thread);
impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
        thread::park();
    }
}

// n 回だけ Pending を返してから終わる Future。返すたびに自分で wake を予約する
async fn steps(name: &str, n: u32) -> u32 {
    for i in 1..=n {
        let mut yielded = false;
        poll_fn(|cx| {
            if yielded {
                Poll::Ready(())
            } else {
                yielded = true;
                cx.waker().wake_by_ref(); // すぐにまた poll してもらう
                Poll::Pending
            }
        })
        .await;
        println!("  {name}: step {i}");
    }
    n
}

// 二つの Future を交互に poll する。両方が終わったら結果を組で返す
async fn join2<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut ra, mut rb) = (None, None);
    poll_fn(|cx| {
        if ra.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                ra = Some(v);
            }
        }
        if rb.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                rb = Some(v);
            }
        }
        if ra.is_some() && rb.is_some() {
            Poll::Ready((ra.take().unwrap(), rb.take().unwrap()))
        } else {
            Poll::Pending
        }
    })
    .await
}

fn main() {
    let (x, y) = block_on(join2(steps("A", 2), steps("B", 3)));
    println!("x={x} y={y}"); // A と B の step が交互に表示される
}
```

スレッドは一本しかないのに、A と B が交互に進みます。`Pending` を返して譲るたびに、もう一方が `poll` されるからです。Tokio の `tokio::join!` マクロや、futures クレートの `join` は、これを一般化したものです。

## 6. `tokio::spawn` と `Send + 'static`

`tokio::spawn` に渡す Future には、`Send + 'static` という条件が付きます。第9回の `thread::spawn` と同じ条件で、理由も同じです。

- `'static`：起動したタスクは、起動した関数が終わった後も動き続けるかもしれない。だからローカル変数を借用できない。
- `Send`：マルチスレッドのランタイムは、タスクを途中で別のスレッドに移して `poll` することがある。

ローカル変数を借用する `async` ブロックを `'static` を要求する関数に渡すと、E0373 になります（[borrowed_future.rs](../examples/diagnostics/borrowed_future.rs)）。`thread::spawn` と同じく、`async move` で所有権を渡すか、`Arc` で共有します。

<!-- standalone -->
```rust
use std::future::Future;
use std::sync::Arc;

// tokio::spawn と同じ条件を要求するだけの関数
fn spawn_like<F: Future + Send + 'static>(future: F) -> F {
    future
}

fn main() {
    let lines = Arc::new(vec!["INFO|a".to_string(), "ERROR|b".to_string()]);
    let for_task = Arc::clone(&lines); // タスク用の所有者を一つ増やす
    let future = spawn_like(async move {
        // async move：for_task の所有権を Future の中へ移す
        for_task.iter().filter(|l| l.starts_with("ERROR")).count()
    });
    drop(future); // ここでは動かさない。条件を満たすことだけを確かめる
    println!("元の所有者も使える: {} lines", lines.len());
}
```

`Send` については、`async` ならではの注意点があります。`.await` をまたいで保持している変数は、Future の中に保存されます。`Rc` や `std::sync::MutexGuard` のような `Send` でない値を `.await` の向こうまで持っていると、Future 全体が `Send` でなくなります。コンパイラは「future cannot be sent between threads safely」というエラーを出し、どの変数がどの `.await` をまたいでいるかを示します。直し方は、`Arc` に替えるか、`.await` の前にスコープを閉じて値を落とすことです。

<!-- standalone -->
```rust
use std::future::Future;
use std::rc::Rc;

fn spawn_like<F: Future + Send + 'static>(future: F) -> F {
    future
}

async fn tick() {}

fn main() {
    let future = spawn_like(async {
        let length = {
            // Rc はこのブロックの中だけで使い、.await の前に落とす
            let name = Rc::new(String::from("job"));
            name.len()
        };
        tick().await; // ここをまたいで保持しているのは usize だけなので、Future は Send
        length
    });
    drop(future);
    println!("Rc を .await の前に落とせば、Send の条件を満たす");
}
```

どうしても `Send` でない値を使いたいときは、`LocalSet` の上で `spawn_local` を使うと、同じスレッドの中だけで動くタスクとして起動できます。動作例の [spawn_send](../examples/demo/src/bin/spawn_send.rs) は、`Arc` と `tokio::spawn`、`Rc` と `spawn_local` を並べています。

## 7. タイムアウトとキャンセル

`tokio::time::timeout(期限, Future)` は、期限までに Future が終わらなければ `Err(Elapsed)` を返します。期限が来たとき、`timeout` は中の Future を `drop` します。Rustの非同期処理における「キャンセル」とは、この `drop` のことです。

![期限、停止、取り消しを区別する。timeoutがElapsed：結果が期限内に得られなかった。所有するFutureをdrop：そのFutureのローカル状態を破棄。外部へ済んだ作用：自動ロールバックとは限らない](figures/cancellation-boundary.png)

図3：タイムアウトで捨てられるのは Future の中の状態だけ。外へ済ませた作用は残る。

`drop` された Future は、最後に止まった `.await` から先へ二度と進みません。その時点で保持していたローカルな値は `Drop` で片付けられます。テストの `cancelled_future_drops_local_state` は、`Drop` を実装した値を Future の中に置き、タイムアウトの後でそれが片付けられたことを確かめています。

<!-- standalone -->
```rust
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct Noop;
impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
}

struct Probe(&'static str);
impl Drop for Probe {
    fn drop(&mut self) {
        println!("  drop: {}", self.0); // Future が捨てられると、中の値も片付けられる
    }
}

// 永遠に終わらない Future
async fn forever() {
    let _probe = Probe("Future の中のローカル変数");
    poll_fn(|_| Poll::<()>::Pending).await;
    println!("ここには来ない");
}

fn main() {
    let waker = Waker::from(Arc::new(Noop));
    let mut cx = Context::from_waker(&waker);
    {
        let mut future = pin!(forever());
        for _ in 0..3 {
            // 期限の代わりに、三回 poll したら諦める
            assert!(future.as_mut().poll(&mut cx).is_pending());
        }
        println!("諦めて捨てる");
    } // ここで future が drop される＝キャンセル
    println!("キャンセル後");
}
```

キャンセルは巻き戻しではありません。キャンセルされる前に外へ書き出したもの（ファイルへの書き込み、ネットワークへの送信、共有の `Vec` への追加）はそのまま残ります。動作例の [cancel](../examples/demo/src/bin/cancel.rs) は、三件を受信する処理を二件目の後で打ち切り、Future の中の `Vec` は失われ、外の記録は残ることを示します。

途中でキャンセルされても、データを失ったり不整合を残したりしない Future を「キャンセル安全（cancel safe）」と呼びます。複数の Future のうち最初に終わったものを採用する `tokio::select!` マクロでは、負けた側の Future がその場で `drop` されるので、ループの中で `select!` を使うときは、各分岐の Future がキャンセル安全かどうかを確かめます。Tokio の文書は、各関数がキャンセル安全かどうかを明記しています。

`spawn` したタスクは、`JoinHandle` を `drop` しても止まりません（第9回のスレッドと同じです）。外から止めるには `JoinHandle::abort` を呼びます。止められたタスクの `JoinHandle` を `await` すると、`is_cancelled()` が真の `JoinError` が返ります。

## 8. ブロッキング処理を混ぜない

`async fn` の中で、`std::thread::sleep` や、時間のかかる計算や、同期のファイル読み込みを行うと、その間スレッドは譲られずに止まります。`current_thread` のランタイムでは、ほかのすべてのタスクが止まります。

譲る点のない計算がほかのタスクを止める様子は、第5節の `join2` で確かめられます。片方が `.await` せずに計算だけをすると、もう片方はその計算が終わるまで一度も `poll` されません。

<!-- standalone -->
```rust
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct Noop;
impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
}

fn run<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Noop));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

// 一回だけ譲る
async fn yield_once() {
    let mut done = false;
    poll_fn(|_| if done { Poll::Ready(()) } else { done = true; Poll::Pending }).await;
}

fn main() {
    let order = std::cell::RefCell::new(Vec::new());
    run(async {
        let busy = async {
            let mut x: u64 = 0;
            for i in 0..1_000_000 {
                x = x.wrapping_add(i); // .await がないので、途中で譲らない
            }
            order.borrow_mut().push("busy 終了");
            x
        };
        let polite = async {
            order.borrow_mut().push("polite 開始");
            yield_once().await;
            order.borrow_mut().push("polite 終了");
        };
        let mut busy = pin!(busy);
        let mut polite = pin!(polite);
        let (mut busy_done, mut polite_done) = (false, false);
        // busy を先に poll する。busy が終わるまで polite は始まらない。
        // 終わった Future をもう一度 poll してはいけないので、終わったかどうかを覚えておく
        poll_fn(|cx| {
            if !busy_done {
                busy_done = busy.as_mut().poll(cx).is_ready();
            }
            if !polite_done {
                polite_done = polite.as_mut().poll(cx).is_ready();
            }
            if busy_done && polite_done { Poll::Ready(()) } else { Poll::Pending }
        })
        .await;
    });
    println!("{:?}", order.into_inner());
}
```

| 処理 | `async fn` の中で | 代わりに |
| --- | --- | --- |
| 一定時間待つ | `std::thread::sleep` は不可 | `tokio::time::sleep(..).await` |
| 重い計算 | そのまま書くとほかのタスクを止める | `tokio::task::spawn_blocking` |
| 同期のファイル読み込み | 短いなら許容、長いなら止める | `tokio::fs`、または `spawn_blocking` |
| `std::sync::Mutex` | `.await` をまたいで持たなければ可 | またぐなら `tokio::sync::Mutex` |

配布コードの `blocking_sum` は、合計の計算を `spawn_blocking` で専用のスレッドに渡しています。

```rust
pub async fn blocking_sum(values: Vec<u32>) -> Result<u64, tokio::task::JoinError> {
    // values は move で別スレッドへ渡す（spawn_blocking も 'static を要求する）
    tokio::task::spawn_blocking(move || values.into_iter().map(u64::from).sum()).await
}
```

`u64::from` で一つずつ広げてから足しているのは、`u32` のまま足すと `u32::MAX` を二つ足した時点であふれるからです。テストの `wide_sum` はこれを見つけます。

計算が十分に短いなら、`spawn_blocking` は要りません。スレッドの受け渡しにも費用がかかるからです。どのくらいから分けるかは測って決めるもので、この講座では測っていません。

## 9. trait の中の `async fn` と、async クロージャ

Rust 1.75 から、trait の中に `async fn` を書けます。第6回の出力先の trait を、非同期の入力に応用すると次のようになります。

<!-- standalone -->
```rust
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct Unpark(Thread);
impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
        thread::park();
    }
}

// 行を一つずつ返す入力。実装によっては待ちが入る
trait LineSource {
    async fn next_line(&mut self) -> Option<String>;
}

struct Memory(Vec<&'static str>);

impl LineSource for Memory {
    async fn next_line(&mut self) -> Option<String> {
        self.0.pop().map(str::to_string)
    }
}

// ジェネリクスで受け取る。async fn を含む trait は dyn にできない
async fn count_errors<S: LineSource>(source: &mut S) -> usize {
    let mut n = 0;
    while let Some(line) = source.next_line().await {
        n += usize::from(line.starts_with("ERROR"));
    }
    n
}

fn main() {
    let mut source = Memory(vec!["INFO|a", "ERROR|b", "ERROR|c"]);
    println!("errors = {}", block_on(count_errors(&mut source)));
}
```

`async fn` を含む trait は、第6回の意味で dyn 互換ではありません。`async fn` の戻り値の Future の型が実装ごとに違い、vtable に一つの型として載せられないからです。`dyn` で使いたいときは、戻り値を `Pin<Box<dyn Future<Output = ..> + Send + '_>>` にする書き方や、async-trait クレートを使います。公開する trait に `async fn` を書くと、戻り値の Future が `Send` かどうかを利用者が指定できない、という Lint の警告も出ます。

Rust 1.85 からは、async クロージャ（`async |x| { .. }`）も書けます。呼ぶと Future を返すクロージャで、第7回の `Fn` 系と同じく `AsyncFn`・`AsyncFnMut`・`AsyncFnOnce` という trait を実装します。

<!-- standalone -->
```rust
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct Unpark(Thread);
impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
        thread::park();
    }
}

// async クロージャを受け取る関数。AsyncFn は Fn の非同期版
async fn apply_all(values: &[u32], f: impl AsyncFn(u32) -> u32) -> Vec<u32> {
    let mut out = Vec::new();
    for &v in values {
        out.push(f(v).await);
    }
    out
}

fn main() {
    let offset = 100; // クロージャが借用で捕まえる
    let result = block_on(apply_all(&[1, 2, 3], async |n| n + offset));
    println!("{result:?}");
}
```

動作例の [async_trait](../examples/demo/src/bin/async_trait.rs) は、Tokio の `sleep` を使う遅い入力と、メモリ上の入力の二つの実装を同じ関数で数えます。

## 10. 時間に依存するテストを決定的にする

`sleep` や `timeout` を使うコードを、本物の時計でテストすると、遅く、しかも負荷によって結果が揺れます。配布コードのテストは、Tokio の仮想時刻を使っています。

```rust
fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true) // 時計を止めた状態で始める（test-util 機能）
        .build()
        .expect("test runtime")
        .block_on(future)
}
```

時計が止まっていると、すべてのタスクが待ちに入った時点で、ランタイムは次に起きるべき時刻まで時計を一気に進めます。`timeout(1秒, 10秒の sleep)` は、実際には一瞬で `Err(Elapsed)` になります。`overlap_waits` テストが「20ms 以上 30ms 未満」という狭い範囲を確かめられるのは、時刻が決定的だからです。

PythonではunittestのIsolatedAsyncioTestCaseやpytest-asyncio、Javaでは仮想時間のスケジューラを持つリアクティブなライブラリが、同じ目的で使われます。

## 11. Rubyとの比較

Rubyには言語としての `async`/`await` はありませんが、`Thread` と `Queue`、Ruby 3 の Fiber スケジューラで同じ問題に取り組みます。タイムアウトは標準ライブラリの `Timeout` で書けます。

<!-- compare -->
```ruby
require "timeout"

def wait_value(value, seconds)
  sleep seconds
  value
end

started = Process.clock_gettime(Process::CLOCK_MONOTONIC)
threads = [[3, 0.01], [5, 0.02]].map { |v, s| Thread.new { wait_value(v, s) } }
pair = threads.map(&:value)
elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC) - started
puts "pair=#{pair.inspect} overlapped=#{elapsed < 0.03}"

begin
  Timeout.timeout(0.001) { wait_value(7, 0.02) }
rescue Timeout::Error
  puts "timed_out=true"
end
```

Rubyの `Timeout.timeout` は、別のスレッドから対象のスレッドに例外を割り込ませる仕組みで、割り込まれる位置を選べません。Rustのキャンセルは、Future が `.await` で止まっている位置でしか起こらないので、キャンセルされうる場所がコードの上に見えます。

## 12. 配布コードを読む

完成例は [solutions/reference/src/lib.rs](../solutions/reference/src/lib.rs) にあります。

| 関数 | 何を待つか | 戻り値 | この回の論点 |
| --- | --- | --- | --- |
| `wait_value` | `sleep` | `u32` | `async fn` は Future を返す。`sleep` は譲る |
| `collect_pair` | 二つのタスク | `Result<(u32, u32), JoinError>` | 起動してから待つ、完了順と入力順 |
| `bounded_value` | 期限付きの待ち | `Result<u32, Elapsed>` | タイムアウトは Future の `drop` |
| `blocking_sum` | 別スレッドの計算 | `Result<u64, JoinError>` | `spawn_blocking`、`move`、桁あふれ |

`collect_pair` でよくある誤りは、`wait_value(3, ..).await` と `wait_value(5, ..).await` を順に書くことです。値は正しいので `pair_values` は通りますが、30ms かかるので `overlap_waits` が失敗します。

`bounded_value` でよくある誤りは、`wait_value` を先に `.await` してから `timeout` に渡そうとすることです。`.await` した時点で待ちが終わっているので、期限の意味がなくなります。`timeout` には、まだ動かしていない Future を渡します。

`blocking_sum` でよくある誤りは、`spawn_blocking` の中で `values.iter().sum::<u32>()` と書くことです。`wide_sum` で桁があふれ、デバッグビルドではパニックします。

```sh
cargo run --locked --manifest-path lectures/10-async-and-final-review/examples/demo/Cargo.toml
cargo run --locked --manifest-path lectures/10-async-and-final-review/examples/demo/Cargo.toml --bin overlap
```

動作例には、本文の節に対応する実行プログラムが四つあります。

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [overlap](../examples/demo/src/bin/overlap.rs) | 2、5 | 順に待つ場合と重ねる場合の時間、Future の遅延評価 |
| [spawn_send](../examples/demo/src/bin/spawn_send.rs) | 6 | `tokio::spawn` と `Arc`、`spawn_local` と `Rc` |
| [cancel](../examples/demo/src/bin/cancel.rs) | 7 | タイムアウトで失われる状態と残る作用、`abort` |
| [async_trait](../examples/demo/src/bin/async_trait.rs) | 9 | trait の中の `async fn`、async クロージャ |

## 13. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、すべて仮想時刻のランタイムで動きます。

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `wait_returns` | 待った後に値を返す | 値の取り違え | 授業内 |
| `pair_values` | `(3, 5)` を入力の順で返す | 完了順のまま並べる | 授業内 |
| `overlap_waits` | 20ms 以上 30ms 未満 | 順に `await` する | 授業内 |
| `times_out` | 期限切れで `Err` | 期限を無視する | 授業内 |
| `within_limit` | 期限内なら `Ok(7)` | 常に失敗にする | 授業内 |
| `future_is_lazy` | Future を作っただけでは時間が進まない | 作った時点で待つ | 授業内 |
| `blocking_values` | `[1, 2, 3]` の合計が6 | 合計を計算しない | 事後課題 |
| `blocking_empty` | 空なら0 | 空でパニックする | 事後課題 |
| `wide_sum` | `u32::MAX` 二つで 8589934590 | `u32` のまま足してあふれる | 事後課題 |
| `cancelled_future_drops_local_state` | タイムアウトで中の値が片付けられる | （キャンセルの意味を説明するためのテスト） | 事後課題 |

最後のテストは、配布コードの関数を呼んでいません。Tokio の `timeout` そのものの性質を確かめ、第7節の「キャンセルは `drop`」をコードで示すためのものです。

## 14. 演習と事後課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。`starter` の初期状態では、`cargo check` は成功し、`cargo test` は0件成功・6件失敗・4件保留になります。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。

```sh
cd lectures/10-async-and-final-review/exercises/starter
cargo test --locked overlap_waits
```

診断例は四つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

| ファイル | 規則 |
| --- | --- |
| [rejected.rs](../examples/diagnostics/rejected.rs) | `async fn` の戻り値は値ではなく Future |
| [await_outside_async.rs](../examples/diagnostics/await_outside_async.rs) | `.await` は `async` の中でだけ |
| [borrowed_future.rs](../examples/diagnostics/borrowed_future.rs) | `'static` を要求する関数に、借用する Future は渡せない |
| [recursive_async.rs](../examples/diagnostics/recursive_async.rs) | 再帰する `async fn` は箱に入れる |

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は `blocking_sum` の実装と、キャンセルのテストの意味の説明、そして最終成果物のレビューで受けた指摘を一つ直すことです。詳細は [事後課題](../assignments/homework.md) にあります。

## 15. 総合レビュー：最終成果物を説明する

授業の後半は、最終成果物の発表と相互レビューです。進め方と時間配分は [最終成果物の発表と相互レビュー](../assignments/final-review.md) に、必須の要件は [評価基準](../../../docs/assessment.md) にあります。作業の起点は [project/log-summary](../../../project/README.md) です。

発表では、動くことを見せるだけでなく、各回で学んだ判断を自分のコードで説明します。

| 回 | 説明すること | 確かめ方 |
| --- | --- | --- |
| 2〜3 | どの値を所有し、どこで借用しているか。複製している場所とその理由 | `clone` の箇所を挙げる |
| 4 | 型で防いでいる矛盾。状態を `enum` にした箇所 | 作れない値の例を挙げる |
| 5 | 空入力、不正な形式、ファイル不在、出力の失敗をどう区別しているか | 終了コードと標準エラーを見せる |
| 6〜7 | 抽象化（trait、クロージャ）が、実際の変更の要求に対応しているか | 差し替えた実装を見せる |
| 8 | 公開APIと内部の区別、テストの三層 | `cargo test` の出力 |
| 9〜10 | 並行化・非同期化したか、しなかったか、その理由 | 逐次版と結果が一致すること |

非同期化は必須ではありません。ローカルのファイルを一つ読んで集計するCLIは、待ちがほとんどないので、非同期にしても得るものは少ないでしょう。「しなかった理由」を説明できれば、それも一つの設計判断です。逆に非同期化した場合は、どの待ちが重なるようになったのかを示します。

レビューする側は、「良かった」という感想だけでなく、要件と観察した動作に基づいて指摘します。まだ測っていない性能や、作っていない機能を、完成したものとして扱わないようにします。指摘を受けた側は、すべてを採用する必要はありません。元の設計の意図と比べて、採用するかどうかを判断し、その理由を残します。

## 16. まとめと今後

今回の要点は三つです。

- `async fn` を呼ぶと Future ができる。ランタイムが `poll` して初めて動き、`.await` は「ここで譲る」印。
- 待ちを重ねるには、タスクを先に起動してから待つ。`tokio::spawn` は `thread::spawn` と同じく `Send + 'static` を要求する。
- タイムアウトとキャンセルは Future の `drop`。中の状態は片付けられるが、外へ済ませた作用は戻らない。

今回扱わなかったものもあります。`Pin` と自己参照の詳しい規則、`Stream`、`tokio::sync` のチャネルとロック、マルチスレッドのランタイムでの作業の盗み合い（work stealing）、ネットワークの入出力は、発展編の内容です。

第1回から第10回で、Rustで小さなCLIを設計し、検証し、説明するための道具がそろいました。第11回からは、ここで作った契約を基準に、AIと協働して仕様を書き、検証し、レビューする方法を扱います。

## 一次資料

- [The Rust Programming Language 17. Fundamentals of Asynchronous Programming](https://doc.rust-lang.org/book/ch17-00-async-await.html)：Future、`async`/`.await`、ランタイムの役割。
- [Asynchronous Programming in Rust（Async Book）](https://rust-lang.github.io/async-book/)：Future の内部、`Pin`、実行器の仕組み。
- [std::future::Future](https://doc.rust-lang.org/std/future/trait.Future.html)：`poll` の契約。
- [std::task::Wake](https://doc.rust-lang.org/std/task/trait.Wake.html)：第3節の最小のランタイムの元になった例。
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)：ランタイム、`spawn`、`select!`、キャンセル。
- [tokio::time::timeout](https://docs.rs/tokio/1.54.1/tokio/time/fn.timeout.html) と [tokio::task::spawn_blocking](https://docs.rs/tokio/1.54.1/tokio/task/fn.spawn_blocking.html)：配布コードで使った関数。
- [Announcing Rust 1.75.0（async fn in traits）](https://blog.rust-lang.org/2023/12/28/Rust-1.75.0/)：trait の中の `async fn`。
