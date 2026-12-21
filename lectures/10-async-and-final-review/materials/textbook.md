# 第10回 講義テキスト：非同期処理と総合レビュー

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第9回では、複数のファイルをスレッドを使って同時に読みました。スレッドは便利ですが、一本ごとにOSの資源を使います。数十本程度なら問題はありませんが、数千の接続の応答を待つような場面には向いていません。応答を待っている間のスレッドは、何もせずに資源を抱えているだけだからです。そこで今回の前半では、「待ち時間のある処理をどう構成するか」という問いを立てます。

この問いに対する答えの一つが、非同期処理です。`async fn` は、途中で「ここで待つ」と宣言して、実行を譲ることのできる関数です。譲られた実行は、その間に別の処理を進めるために使われます。少ないスレッドで多くの待ちをさばけるのは、このためです。PythonのasyncioやJavaScriptの `async`/`await` に慣れている人なら、書き方はすぐに読めるでしょう。ただし、違う点が二つあります。一つは、Rustの `async fn` は呼んだだけでは何も動かないことです。もう一つは、それを動かす仕組みであるランタイムを言語が内蔵しておらず、ライブラリとして選ぶことです。この講座では Tokio を使います。

後半は、第1〜10回の総合レビューにあてます。第3回から育ててきた `logsum` を題材にして、所有と借用、型による状態の表現、失敗の扱い、抽象化、並行処理の判断といった、これまでに学んだことを、自分のコードを使って説明し合います。そこで挙がった改善の候補が、第11〜13回でAIと協働して仕様を書き、検証し、レビューする対象になります。最終成果物の発表は第13回です。

この本文は、授業中に参照するためのものであると同時に、授業後に自分で読み返して復習するためのものでもあります。各節のコード例のうち、`standalone` と印を付けたものは、標準ライブラリだけで単独に実行できます。Tokio を使う例は、動作例のプログラムから抜き出したものです。

授業はおおよそ次の表の時間配分で進めます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- `async fn` を呼ぶと Future ができ、ランタイムが `poll` して初めて動くことを説明できる。
- 順に `await` する場合と、タスクを起動して待ちを重ねる場合の違いを、時間で説明できる。
- `tokio::spawn` が `Send + 'static` を要求する理由を、第9回の `thread::spawn` と対応付けて説明できる。
- タイムアウトとキャンセルが Future の `drop` であり、外へ済ませた作用は巻き戻らないことを説明できる。
- `tokio::select!` で、複数の待ちのうち先に終わったものを選び、残りを中止できる。
- 自分の成果物で非同期化が必要かどうかを判断し、その理由を説明できる。

## 1. 待つ処理と、計算する処理

非同期処理の書き方に入る前に、そもそも何のための仕組みなのかを確かめておきます。並行処理が欲しくなる理由は、大きく分けて二つあります。何かを待っている時間が長い場合と、計算そのものに時間がかかる場合です。両者の性質の違いを表にまとめます。

![待つ処理と、計算する処理の表（列：性質・例・時間の使われ方・向いている方式）](figures/tables/table-02.png)

非同期処理が得意なのは、表の前者、つまり待つ処理のほうです。千の接続が応答を待っているとき、千本のスレッドを作る代わりに、一本のスレッドが「応答が来た接続」だけを順に処理していく、というのが非同期処理の考え方です。逆に、計算に時間がかかる処理を `async fn` にしても、速くはなりません。計算している間は譲る点、つまり `.await` がないので、同じスレッドにいるほかのタスクはその間止まってしまいます。

ここで、よくある誤解に触れておきます。それは、`async` を付ければ処理が並列に、つまり複数のCPUで同時に動くと思い込むことです。`async` が与えてくれるのは「待っている間に実行を譲る」という能力だけです。複数のCPUを使うかどうかは、ランタイムの設定で決まります。この講座の演習では、スレッド一本で動く `current_thread` のランタイムを使います。

## 2. `async fn` を呼ぶと Future ができる

非同期処理の性質がわかったところで、いよいよ `async fn` そのものを見ていきます。まず驚くかもしれないのは、`async fn` の戻り値の型が、書いた型そのものではないことです。`async fn value() -> u32` を呼ぶと返ってくるのは `u32` ではなく、「いずれ `u32` を返す Future」という値です。しかも、この時点では本体はまだ一行も動いていません。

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

実行してみると、「本体が動いた」という表示は一度も出てきません。`value()` を呼んで Future を作り、その型と大きさを表示し、最後に一度も動かさないまま捨てているからです。

この性質から、よくあるエラーも説明できます。`let n: u32 = value();` と書くと、`u32` を期待したところに Future があるので、E0308 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。Future から値を取り出すには `.await` を付けますが、`.await` は `async fn` や `async` ブロックの中でしか書けません。普通の関数の中で書くと E0728 になります（[await_outside_async.rs](../examples/diagnostics/await_outside_async.rs)）。

呼んだだけでは動かない、という点は、言語によって扱いが分かれます。PythonのコルーチンはRustと同じで、呼んだだけでは動きません。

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

一方、JavaScriptの `async` 関数は、呼んだ時点で最初の `await` まで実行されます。JavaのCompletableFutureはさらに積極的で、作った時点で別のスレッドで動き始めます。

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

Rustの Future がこのように遅延評価になっているのは、第7回のイテレータと同じ設計の考え方によるものです。組み立てるだけなら費用がかからず、いつ、どこで動かすかを呼び出し側が決められます。テストの `future_is_lazy` は、Future を作った時点ではまだ時間が進まないことを確かめています。

## 3. Future と poll：ランタイムは何をしているか

呼んだだけでは動かないのなら、Future はいったい誰が動かしているのでしょうか。その答えがランタイムです。ランタイムが何をしているかを知るために、まず Future の定義を見ておきます。Future は、標準ライブラリの trait です。

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

ランタイムは、この Future の `poll` を呼びます。呼ばれた Future は、もう終わっていれば `Poll::Ready(値)` を、まだ終わっていなければ `Poll::Pending` を返します。`Pending` を返すときには、引数の `cx` に入っている Waker を、「準備ができたら起こしてほしい」という頼みと一緒に、待ち合わせの相手（タイマーやソケットなど）に預けておきます。そして起こされたら、ランタイムはもう一度 `poll` を呼びます。この流れを図にしたのが次の図です。

![Futureを作ることと、実行することは違う。async fnを呼ぶ：まだ結果ではなくFutureを作る。ランタイムが実行：pollし、待機なら他の処理へ譲る。awaitの結果：完了した値または失敗を受け取る](figures/future-runtime.png)

図1：`async fn` の呼び出しは Future を作るだけ。ランタイムが `poll` を繰り返して、完了した値を取り出す。

図1のように、`async fn` を呼ぶことと、それを実行することとは別のことです。こうして仕組みを言葉にしてみると、ランタイムの仕事は意外と単純に見えてきます。実際、最も小さなランタイムなら、標準ライブラリだけで書けます。`poll` して、`Pending` ならスレッドを眠らせ、起こされたらまた `poll` する、という繰り返しです。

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

この例の `async` の本体には、実際に待つ処理がありません。そのため、一回の `poll` で終わります。もし `.await` で待つ処理があれば、その時点で `Pending` が返り、本体の残りは次の `poll` に持ち越されます。これを可能にしているのがコンパイラです。コンパイラは `async fn` の本体を、「どの `.await` まで進んだか」と「そこで保持している変数」を持つ状態機械に変換します。第4回で見た `enum` のようなものだと考えるとよいでしょう。第2節の例で表示した Future の大きさとは、この状態機械の大きさのことです。

状態機械だと考えると、もう一つのエラーも理解できます。自分自身を `.await` する再帰の `async fn` を書くと、E0733 になります（[recursive_async.rs](../examples/diagnostics/recursive_async.rs)）。状態機械が自分自身を含むことになり、大きさが決まらなくなるからです。

それでも再帰を書きたいときは、再帰呼び出しの Future を `Box::pin` でヒープに置きます。箱へのポインタの大きさは決まっているので、状態機械の大きさも決まるようになります。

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

`depth` は戻り値の型を明示し、再帰呼び出しを `Box::pin` で包んでいます。ただ、コメントにもあるように、多くの場合、再帰はループで書き直せますし、そのほうが箱も要りません。

ここまでの例で何度も出てきた `Pin` についても、簡単に触れておきます。`Pin` は、「この値はもうメモリ上で動かさない」という約束を表す型です。状態機械は、自分の中の変数への参照を持つことがあるので、`poll` を始めた後で別の場所へ移動されると、その参照が壊れてしまいます。そのため、`pin!` マクロや `Box::pin` で固定してから `poll` するのです。もっとも、普段 `async`/`.await` を書くときにはランタイムがこれを扱ってくれるので、自分で書くことはまれです。

ここで見た `block_on` に、タイマー、ソケットの監視、多数のタスクの順番待ちの管理などを加えたものが Tokio だ、と考えておけば十分です。

## 4. ランタイムを入口で一つ作る

ランタイムの役割がわかったので、次は実際のプログラムのどこでランタイムを作るかを考えます。`logsum` の `main` は、第8回から変わらず同期の関数のままです。`--timeout-ms` が指定されたときだけ、`app.rs` の中で Tokio のランタイムを作り、非同期の読み込みを最後まで動かします。

```rust
/// 非同期版。同期の main から呼ぶので、ここでランタイムを作り、block_on で完了まで待つ
fn load_with_timeout(args: &Args, limit: Duration) -> anyhow::Result<Vec<Parsed>> {
    let names: Vec<String> = args.paths.iter().map(|p| p.display().to_string()).collect();
    // マルチスレッドのランタイム（rt-multi-thread 機能）。作れなければ文脈つきの失敗にする
    let runtime =
        tokio::runtime::Runtime::new().context("非同期ランタイムを起動できませんでした")?;
    // 普通の関数から Future を最後まで動かす。names と FileFetch は所有権ごと渡す
    let results = runtime.block_on(fetch_all(FileFetch, names, limit, args.policy()));
    results
        .into_iter()
        .map(|result| result.context("集計に失敗しました"))
        .collect()
}
```

ランタイムを作り、`block_on` で `fetch_all` の Future を完了まで動かしている点は、第3節の小さなランタイムと同じ形です。

Tokio のサンプルを見ると、よく `#[tokio::main]` という属性が付いています。これは、上の数行に相当するコードを生成するマクロです。`async fn main()` に付けると、マルチスレッドのランタイムを作って `block_on` する `main` に書き換えてくれます。

```rust
#[tokio::main] // macros と rt-multi-thread 機能が要る
async fn main() {
    let pair = tokio::join!(async { 3 }, async { 5 }); // 二つの Future を同時に進めて両方待つ
    println!("{pair:?}");
}
```

では、なぜ `logsum` は `#[tokio::main]` を使わないのでしょうか。それは、非同期が必要になるのが `--timeout-ms` の経路だけだからです。順次版・`scope` 版・rayon 版の経路ではランタイムを作らずに済み、第8〜9回のコードがそのまま動きます。全体が非同期の入出力でできているプログラムであれば、`#[tokio::main]` で入口を非同期にするのが素直な書き方です。なお、テストでは同じ形の `#[tokio::test]` を使いますが、これは第10節で扱います。

`main`のどの経路でランタイムを作るのかを図にすると、次のようになります。

![logsumのmainは同期の関数のまま。順次版、scope版、rayon版の経路ではランタイムを作らない。--timeout-msの経路だけが、load_with_timeoutでRuntime::newを一回呼び、block_onでfetch_allのFutureを完了まで動かす。async fnの中で別のランタイムを作ってblock_onすると、Tokioはパニックする。](figures/runtime-entry.png)

図2：ランタイムは入口で一つだけ作る。非同期が要る経路に限れば、ほかの経路は今までどおり動く。

Tokio を使うために、`Cargo.toml` では、使う機能だけを有効にしておきます。第8回で見た feature の仕組みです。

```toml
[dependencies]
tokio = { version = "=1.54.1", features = ["fs", "macros", "rt-multi-thread", "time"] }

[dev-dependencies]
tokio = { version = "=1.54.1", features = ["test-util"] } # テストでだけ時計を止める
```

ランタイムについて覚えておきたい規則がもう一つあります。ランタイムは入口で一つだけ作る、ということです。`async fn` の中でさらにランタイムを作って `block_on` すると、Tokio はパニックします。そのため、ライブラリの関数は `fetch_all` のように `async fn` として公開しておき、どのランタイムで動かすかは利用者（ここでは `app::load_with_timeout`）に任せるようにします。

## 5. 順に待つか、重ねて待つか

ランタイムの置き場所が決まったので、ここからは待ち時間をどう減らすかの話に入ります。二つの待ちを順に `.await` すると、待ち時間は足し算になります。これに対して、先に二つとも起動しておけば、待ちが重なり、長いほうの時間だけで済みます。

```rust
// 順に await：一つ目が終わってから二つ目を始める（合計 30ms）
let a = wait_value(3, Duration::from_millis(10)).await;
let b = wait_value(5, Duration::from_millis(20)).await;

// spawn で先に二つとも起動してから待つ（約 20ms）
let first = tokio::spawn(wait_value(3, Duration::from_millis(10)));
let second = tokio::spawn(wait_value(5, Duration::from_millis(20)));
let (a, b) = (first.await.unwrap(), second.await.unwrap());
```

動作例の [overlap](../examples/demo/src/bin/overlap.rs) を実行すると、`sequential: 3+5 in 30ms`、`spawned: 3+5 in 20ms` と表示されます。ちなみに、この時間は仮想時刻によるもので、実際には待っていません。その仕組みは第10節で扱います。

先に起動しておいて重ねて待つ様子を、図で見ておきます。

![二つの待機を先に登録して重ねる。タスク0：待機10ms：値3とインデックス0を返す。タスク1：待機20ms：値5とインデックス1を返す。JoinSetで受信：完了順を、結果の位置へ戻す](figures/overlap-waits.png)

図3：二つのタスクを先に起動し、終わった順に受け取って、添字で入力の順に戻す。`logsum` の `fetch_all` も同じ形をしている。

図3の形は、そのまま `logsum` の `fetch::fetch_all` の形でもあります。`fetch_all` は `JoinSet` を使っています。`JoinSet` は起動したタスクの集まりで、`join_next` で一つずつ、あるいは `join_all` でまとめて、終わった順に結果を取り出せます。終わる順は入力の順とは限らないので、各タスクの結果に添字を付けておき、受け取った側で並べ直します。第9回の事後課題で、チャネルから結果を集めたときと同じ考え方です。

```rust
let mut set = JoinSet::new();
for (index, name) in names.into_iter().enumerate() {
    let fetcher = Arc::clone(&fetcher); // タスクごとに共有の所有者を一つ増やす
    set.spawn(async move { (index, fetch_one(&*fetcher, name, limit, policy).await) });
}
let mut results: Vec<_> = set.join_all().await; // 終わった順
results.sort_by_key(|(index, _)| *index);        // 入力の順に戻す
```

ところで、待ちを重ねるには、必ずタスクを起動しなければならないのでしょうか。実はそうではなく、タスクを起動せずに、一つのタスクの中で複数の Future を同時に進める方法もあります。標準ライブラリだけで、二つの Future を交互に `poll` する関数を書いてみると、その仕組みが見えてきます。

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

`steps` は、決めた回数だけ `Pending` を返して譲る Future です。`join2` は、受け取った二つの Future を交互に `poll` し、両方が終わったら結果を組にして返します。実行すると、スレッドは一本しかないのに、A と B の step が交互に表示されます。片方が `Pending` を返して譲るたびに、もう一方が `poll` されるからです。Tokio の `tokio::join!` マクロや、futures クレートの `join` は、この仕組みを一般化したものです。

## 6. `tokio::spawn` と `Send + 'static`

前の節では、`tokio::spawn` でタスクを起動して待ちを重ねました。この `tokio::spawn` に渡す Future には、`Send + 'static` という条件が付いています。第9回の `thread::spawn` と同じ条件で、しかも理由も同じです。

![tokio::spawnで起動したタスクは、起動した関数が終わった後も動き続けることがあるので、ローカル変数を借用できず'staticが必要。マルチスレッドのランタイムはタスクを途中で別のスレッドに移すことがあるので、Sendが必要。async moveで所有権を渡すと条件を満たせる。](figures/spawn-static.png)

図4：借用したまま待ちたいなら `join!` で同じ関数の中で待つ。別のタスクにするなら `async move` で所有権を渡す。

図4に書いてあることを、二つの条件に分けて確かめておきます。

- `'static`：起動したタスクは、起動した関数が終わった後も動き続けるかもしれない。そのため、ローカル変数を借用することはできない。
- `Send`：マルチスレッドのランタイムは、タスクを途中で別のスレッドに移して `poll` することがある。

この条件を破ったときにどうなるかも、第9回と同じです。ローカル変数を借用する `async` ブロックを、`'static` を要求する関数に渡すと、E0373 になります（[borrowed_future.rs](../examples/diagnostics/borrowed_future.rs)）。直し方も `thread::spawn` のときと同じで、`async move` で所有権を渡すか、`Arc` で共有します。次の例では、`tokio::spawn` と同じ条件を要求するだけの関数を用意して、条件を満たす書き方を確かめています。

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

`Arc::clone` でタスク用の所有者を一つ増やし、それを `async move` で Future の中へ移しています。元の `lines` は手元に残っているので、最後の行でも使えます。

`Send` については、`async` ならではの注意点もあります。`.await` をまたいで保持している変数は、第3節で見た状態機械の中、つまり Future の中に保存されます。そのため、`Rc` や `std::sync::MutexGuard` のような `Send` でない値を `.await` の向こうまで持ち越すと、Future 全体が `Send` でなくなってしまいます。このときコンパイラは「future cannot be sent between threads safely」というエラーを出し、どの変数がどの `.await` をまたいでいるのかを示してくれます。直し方は、`Arc` に置き換えるか、`.await` の前にスコープを閉じて値を落としてしまうかのどちらかです。後者の書き方を例で見てみます。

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

`Rc` を内側のブロックの中だけで使い、`.await` の前にそのブロックを閉じています。`tick().await` をまたいで保持しているのは `usize` だけなので、Future は `Send` になります。

それでも、どうしても `Send` でない値を使いたいときはどうするか。そういうときは、`LocalSet` の上で `spawn_local` を使えば、同じスレッドの中だけで動くタスクとして起動できます。動作例の [spawn_send](../examples/demo/src/bin/spawn_send.rs) では、`Arc` と `tokio::spawn` の組み合わせと、`Rc` と `spawn_local` の組み合わせを並べて動かしています。

## 7. タイムアウトとキャンセル

待ちを重ねられるようになると、次に気になるのは、いつまでも終わらない待ちをどう打ち切るかです。そのための道具が `tokio::time::timeout(期限, Future)` で、期限までに Future が終わらなければ `Err(Elapsed)` を返します。このとき大事なのは、期限が来たときに `timeout` が中の Future を `drop` するということです。実は、Rustの非同期処理における「キャンセル」とは、この `drop` のことにほかなりません。

![期限、停止、取り消しを区別する。timeoutがElapsed：結果が期限内に得られなかった。所有するFutureをdrop：そのFutureのローカル状態を破棄。外部へ済んだ作用：自動ロールバックとは限らない](figures/cancellation-boundary.png)

図5：タイムアウトで捨てられるのは Future の中の状態だけ。外へ済ませた作用は残る。

図5のように、期限切れ、停止、取り消しはそれぞれ別のことです。`drop` された Future は、最後に止まった `.await` から先へ、二度と進みません。そして、その時点で保持していたローカルな値は、`Drop` によって片付けられます。次の例では、`Drop` を実装した値を Future の中に置き、期限の代わりに三回 `poll` したところで諦めて、その値が片付けられることを確かめています。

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

実行すると、「諦めて捨てる」の後に「drop: Future の中のローカル変数」が表示され、その後に「キャンセル後」が表示されます。「ここには来ない」は表示されません。`logsum` の `fetch_one` でも、期限を過ぎた読み込みの Future は同じように `drop` され、読みかけの内容は捨てられます。

ここで誤解しやすいのは、キャンセルは巻き戻しではない、という点です。キャンセルされる前に外へ書き出したもの、たとえばファイルへの書き込みや、ネットワークへの送信や、共有の `Vec` への追加は、そのまま残ります。動作例の [cancel](../examples/demo/src/bin/cancel.rs) は、三件を受信する処理を二件目の後で打ち切り、Future の中の `Vec` は失われる一方で、外の記録は残ることを示しています。

途中でキャンセルされても、データを失ったり不整合を残したりしない Future のことを、「キャンセル安全（cancel safe）」と呼びます。この性質がとくに問題になるのが、複数の Future のうち最初に終わったものを採用する `tokio::select!` マクロです。`select!` では、負けた側の Future がその場で `drop` されます。そのため、ループの中で `select!` を使うときは、各分岐の Future がキャンセル安全かどうかを確かめる必要があります。Tokio の文書には、各関数がキャンセル安全かどうかが明記されています。第12節では、配布コードの中で実際にこれを確かめます。

なお、`spawn` したタスクのほうは、`JoinHandle` を `drop` しても止まりません。これは第9回のスレッドと同じです。外から止めたいときは `JoinHandle::abort` を呼びます。止められたタスクの `JoinHandle` を `await` すると、`is_cancelled()` が真になる `JoinError` が返ってきます。

## 8. ブロッキング処理を混ぜない

第1節で、計算に時間がかかる処理を `async fn` にしても速くならない、と述べました。ここではそれを、もう少し具体的に見ておきます。`async fn` の中で、`std::thread::sleep` や時間のかかる計算、同期のファイル読み込みなどを行うと、その間スレッドは譲られずに止まってしまいます。`current_thread` のランタイムであれば、ほかのすべてのタスクが止まることになります。

![非同期のタスクは.awaitでスレッドを譲り合って進む。thread::sleepや重い計算は譲らないので、同じスレッドのほかのタスクが止まる。ブロッキング処理はspawn_blockingで専用のスレッドに移す。](figures/blocking-in-async.png)

図6：`.await` は譲る点。譲らない処理は `spawn_blocking` で別のスレッドへ出す。

図6のとおり、`.await` は譲る点です。譲らない処理は、`spawn_blocking` で別のスレッドへ出す必要があります。

譲る点のない計算がほかのタスクを止めてしまう様子は、第5節の `join2` と同じ仕組みで確かめられます。片方が `.await` をせずに計算だけを続けると、もう片方は、その計算が終わるまで一度も `poll` されません。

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

実行結果の並びを見ると、「busy 終了」が「polite 開始」より先に来ています。`busy` を先に `poll` すると、`busy` は百万回のループを終えるまで一度も譲らないので、その間 `polite` は始まることすらできないのです。

では、こうした処理を `async fn` の中で行いたいときは、どうすればよいでしょうか。処理の種類ごとに、`async fn` の中でしてはいけないことと、その代わりに使うものを表にまとめます。

![ブロッキング処理を混ぜないの表（列：処理・async fn の中で・代わりに）](figures/tables/table-03.png)

たとえば大きな配列の合計を `async fn` の中で計算したいなら、`spawn_blocking` を使って専用のスレッドに渡します。

```rust
pub async fn blocking_sum(values: Vec<u32>) -> Result<u64, tokio::task::JoinError> {
    // values は move で別スレッドへ渡す（spawn_blocking も 'static を要求する）
    tokio::task::spawn_blocking(move || values.into_iter().map(u64::from).sum()).await
}
```

ここで `u64::from` で一つずつ広げてから足しているのは、`u32` のまま足すと、`u32::MAX` を二つ足した時点であふれてしまうからです。なお、`logsum` の読み込みでは、ファイルを `tokio::fs::read_to_string` で読み、解析は短い計算なので、`spawn_blocking` は使っていません。もし第9回の rayon の処理を非同期の経路から呼びたいのであれば、`spawn_blocking` の中で呼ぶことになります。

逆に、計算が十分に短いのであれば、`spawn_blocking` は要りません。スレッドの間で処理を受け渡すこと自体にも費用がかかるからです。どのくらいの長さから分けるべきかは、実際に測って決めるものです。この講座では、そこまでは測っていません。

## 9. trait の中の `async fn` と、async クロージャ

ここまでは、普通の関数としての `async fn` を見てきました。第6回で学んだ trait や、第7回で学んだクロージャとも、非同期処理は組み合わせられます。まず trait のほうから見ていきます。Rust 1.75 からは、trait の中に `async fn` を書けるようになりました。第6回の出力先の trait の考え方を、非同期の入力に応用すると、次のようになります。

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

`LineSource` は、行を一つずつ返す入力を表す trait で、`next_line` が `async fn` になっています。実装によっては、ここで待ちが入ることを想定しています。`count_errors` はこの trait をジェネリクスで受け取り、行がなくなるまで `.await` しながら数えています。

ここでコメントに「`async fn` を含む trait は dyn にできない」と書いたことには理由があります。`async fn` を含む trait は、第6回で学んだ意味での dyn 互換になりません。`async fn` が返す Future の型は実装ごとに違うので、vtable に一つの型として載せることができないからです。`dyn` で使いたいときは、戻り値を `Pin<Box<dyn Future<Output = ..> + Send + '_>>` とする書き方をするか、async-trait クレートを使います。また、公開する trait に `async fn` を書くと、戻り値の Future が `Send` かどうかを利用者の側で指定できない、という Lint の警告も出ます。これについては、この節の最後で `logsum` のコードとあわせて見ます。

次はクロージャです。Rust 1.85 からは、async クロージャ（`async |x| { .. }`）も書けるようになりました。呼ぶと Future を返すクロージャで、第7回の `Fn` 系の trait と同じように、`AsyncFn`・`AsyncFnMut`・`AsyncFnOnce` という trait を実装します。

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

`apply_all` は `AsyncFn` を受け取り、各要素についてそれを呼んでは `.await` しています。渡している `async |n| n + offset` は、`offset` を借用で捕まえています。第7回で見た捕まえ方の規則が、ここでもそのまま当てはまります。動作例の [async_trait](../examples/demo/src/bin/async_trait.rs) は、Tokio の `sleep` を使う遅い入力と、メモリ上の入力という二つの実装を、同じ関数で数える例になっています。

さて、上で後回しにした `Send` の問題に戻ります。`logsum` の読み込み元の trait である `Fetch` は、`async fn` を使わずに、戻り値の型を明記した書き方をしています。

```rust
pub trait Fetch {
    // async fn fetch(&self, name: &str) -> io::Result<String>; と書くと、
    // 戻り値の Future が Send かどうかを、trait の利用側が指定できない
    fn fetch(&self, name: &str) -> impl Future<Output = std::io::Result<String>> + Send;
}

impl Fetch for FileFetch {
    fn fetch(&self, name: &str) -> impl Future<Output = std::io::Result<String>> + Send {
        let path = name.to_string(); // 借用の name を、Future に持たせる前に所有する
        async move { tokio::fs::read_to_string(path).await }
    }
}
```

なぜこうしているかというと、`fetch_all` が読み込みを `JoinSet::spawn` に渡すからです。第6節で見たとおり、spawn する Future は `Send` でなければなりません。もし公開する trait に `async fn` と書くと、コンパイラは `async_fn_in_trait` という警告を出し、戻り値が `Send` であることを保証できないというこの問題を知らせてくれます。戻り値を `impl Future<..> + Send` と明記しておけば、すべての実装に `Send` を求められます。実装の側では、`async move { .. }` ブロックを返すようにすれば、中身は `async fn` のときと同じように書けます。テスト用の `FakeFetch` も同じ trait を実装していて、名前ごとに決めた時間だけ `sleep` してから本文を返します。こうすることで、ファイルを用意しなくても、遅い入力や存在しない入力を作れるわけです。

## 10. 時間に依存するテストを決定的にする

前の節で `FakeFetch` が `sleep` を使うと述べましたが、そうなるとテストに時間がかかってしまうのではないか、と心配になるかもしれません。実際、`sleep` や `timeout` を使うコードを本物の時計でテストすると、遅いうえに、マシンの負荷によって結果が揺れてしまいます。そこで `logsum` のテストでは、Tokio の仮想時刻を使っています。

```rust
#[tokio::test(start_paused = true)] // 時計を止めた状態で始める（test-util 機能）
async fn runs_concurrently() {
    let start = tokio::time::Instant::now();
    let _ = fetch_all(fake(), names(&["slow", "slow", "slow"]), ms(1000), Policy::Stop).await;
    // 500ms の待ちが三つでも、同時に待つので全体は約500ms
    assert!(start.elapsed() < ms(600));
}
```

`#[tokio::test]` は、テスト関数ごとにスレッド一本のランタイムを作り、`async fn` の本体を `block_on` する形に書き換えてくれます。第4節で見た `#[tokio::main]` のテスト版です。動作例の [overlap](../examples/demo/src/bin/overlap.rs) と [deadline](../examples/demo/src/bin/deadline.rs) では、同じことを `Builder::new_current_thread().start_paused(true)` を使って明示的に書いています。

`start_paused = true` で時計を止めておくと、何が起きるのでしょうか。時計が止まっていると、すべてのタスクが待ちに入った時点で、ランタイムは次に起きるべき時刻まで、時計を一気に進めます。たとえば `timeout(1秒, 10秒の sleep)` は、実際には一瞬で `Err(Elapsed)` になります。`runs_concurrently` テストが「600ms 未満」と確かめられるのも、`slow_source_times_out` が 500ms の待ちを実際には待たずに終わるのも、こうして時刻が決定的になっているからです。

`runs_concurrently`テストの中で、時計がどう進むのかを図で追ってみます。

![start_pausedで時計を止めたテストでは、三つのタスクが500msの待ちに入って全員が待ちになると、ランタイムが時計を500msへ一気に進め、三つとも完了する。経過時間は約500msで600ms未満になり、実際に500ms待つことはない。](figures/paused-clock.png)

図7：時計を止めると、時刻はランタイムが進める。結果は実行する計算機の速さに左右されない。

他の言語でも、同じ目的の道具が使われています。Pythonでは unittest の IsolatedAsyncioTestCase や pytest-asyncio が、Javaでは仮想時間のスケジューラを持つリアクティブなライブラリがそれに当たります。

## 11. Rubyとの比較

PythonとJavaとは各節で比べてきたので、ここでRubyとも比べておきます。Rubyには、言語としての `async`/`await` はありません。その代わりに、`Thread` と `Queue`、そして Ruby 3 の Fiber スケジューラを使って、同じ問題に取り組みます。タイムアウトは、標準ライブラリの `Timeout` で書けます。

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

前半は、二つのスレッドで待ちを重ねて、合計時間が足し算より短くなることを確かめています。後半は、`Timeout.timeout` で待ちを打ち切っています。

この `Timeout.timeout` は、別のスレッドから対象のスレッドに例外を割り込ませる仕組みで動いているので、割り込まれる位置を選ぶことができません。これに対してRustのキャンセルは、Future が `.await` で止まっている位置でしか起こりません。そのため、キャンセルされうる場所が、コードの上に `.await` として目に見える形で現れている、という違いがあります。

## 12. 配布コードを読む

ここからは、今回学んだことが配布コードの中でどう使われているかを見ていきます。完成例は [solutions/reference/src/fetch.rs](../solutions/reference/src/fetch.rs) にあります。第9回の `logsum` に、`fetch` module と `--timeout-ms` 引数が加わりました。`fetch` module の主な項目を、何を待つのか、何を返すのか、この回のどの論点に関わるのか、という観点で表にまとめます。

![配布コードを読むの表（列：項目・何を待つか・戻り値・この回の論点）](figures/tables/table-04.png)

表に出てくる `FetchError` は、第5回の `LoadError` と同じく thiserror で定義していて、`Io`・`TimedOut`・`Parse` の三つの場合を区別します。どの場合も読み込み元の名前を持っているので、どのファイルで何が起きたのかが表示に出ます。

`fetch_all` は、ファイルごとの結果を `Vec<Result<..>>` として返します。第9回の `load_scoped` は、最初の失敗が見つかると全体を `Err` にしていました。それとは違い、`fetch_all` では遅いファイルが一つあっても、ほかのファイルの結果は残ります。どちらの形で返すかは、呼び出し元の要求によって決まることです。CLI の `--timeout-ms` の経路では、`app` の側でこれを `Result<Vec<_>, _>` へ `collect` して、最初の失敗で止めるようにしています。

`fetch_until` は、全体の締め切りまでに終わった結果だけを集め、残りを中止する関数です。その中心にあるのが、第7節で名前を挙げた `tokio::select!` です。

```rust
let mut finished = Vec::new();
loop {
    tokio::select! {
        // 枝1：次のタスクの完了。終わった順に一つずつ受け取る
        next = set.join_next() => match next {
            Some(Ok(item)) => finished.push(item),
            Some(Err(error)) => std::panic::resume_unwind(error.into_panic()), // タスクの panic
            None => break, // すべて終わった
        },
        // 枝2：全体の締め切り。こちらが先なら、待っていた join_next の Future は drop される
        _ = sleep_until(until) => break,
    }
}
drop(set); // JoinSet を drop すると、まだ動いているタスクは abort される
```

`select!` は、すべての枝の Future を同時に `poll` し、最初に完了した枝の本体だけを実行します。選ばれなかった枝の Future は `drop` されます。ここで第7節のキャンセル安全の話が関わってきます。締め切りの枝が先に終わった場合、`join_next()` の Future は捨てられますが、タスクそのものは `set` の中に残っているので、失うものはありません。そして次の反復では、また `join_next()` を呼べます。このように「捨てられても失うものがない」Future が、キャンセル安全な Future です。`JoinSet::join_next` と `sleep_until` は、どちらも Tokio の文書でキャンセル安全と明記されています。ループを抜けた後の `drop(set)` は、まだ動いているタスクを abort するためのものです。

細かいところですが、締め切りに `sleep(deadline)` ではなく `sleep_until(until)` を使っているのにも理由があります。ループの各反復で締め切りがずれないようにするためです。もし `sleep(deadline)` を毎回作ると、タスクが一つ終わるたびに、残り時間が最初から数え直されてしまいます。

同じ役割の道具は、ほかの言語にもあります。Pythonの `asyncio.wait(tasks, timeout=..., return_when=FIRST_COMPLETED)` や、Javaの `CompletableFuture.anyOf` がそれです。違いは、Rustでは選ばれなかった側が自動的に `drop`、つまり中止されることです。Pythonでは、残ったタスクを自分で `cancel()` する必要があります。

<!-- compare -->
```python
import asyncio

async def fetch(name, delay):
    await asyncio.sleep(delay)
    return name

async def main():
    tasks = [asyncio.create_task(fetch("fast", 0.01)), asyncio.create_task(fetch("slow", 0.5))]
    done, pending = await asyncio.wait(tasks, timeout=0.1)
    for task in pending:
        task.cancel()  # Python では自分で中止する
    print(sorted(t.result() for t in done), len(pending))

asyncio.run(main())
```

この配布コードを書くときに陥りやすい誤りも、関数ごとに挙げておきます。`fetch_all` でよくある誤りは、ループの中で `fetch_one(..).await` を順に書いてしまうことです。結果は正しいので `all_within_limit` は通りますが、第5節で見たように待ちが重ならないので、`runs_concurrently` が失敗します。

`fetch_one` でよくある誤りは、`fetcher.fetch(&name).await` を先に書き、その結果を `timeout` に渡そうとすることです。`.await` した時点で待ちはもう終わっているので、期限を付ける意味がなくなってしまいます。`timeout` には、まだ動かしていない Future を渡す必要があります。

`fetch_until` でよくある誤りは、`select!` の後で `set` を `drop` せずに `join_all` してしまうことです。こうすると、締め切りを過ぎた後も遅いタスクを最後まで待つことになり、締め切りを設けた意味がなくなります。

実際に動かすときは、次のコマンドを使います。一行目は `--timeout-ms` を付けた集計、二行目は `fetch_until` の動作例です。

```sh
cargo run --locked --manifest-path lectures/10-async-and-final-review/examples/demo/Cargo.toml -- shared/data/sample.log --timeout-ms 1000
cargo run --locked --manifest-path lectures/10-async-and-final-review/examples/demo/Cargo.toml --bin deadline
```

二行目の動作例の出力は次のとおりです。仮想時刻を使っているので、何度実行しても同じ結果になります。

```text
elapsed: 100ms
done    fast: Ok(2)
done    medium: Ok(1)
pending ["slow"]
```

締め切りの100msまでに `fast` と `medium` が終わり、`slow` は中止されています。このほかにも、動作例には本文の節に対応する実行プログラムが五つ用意してあります。どの節と対応しているかは、次の表のとおりです。

![配布コードを読むの表（列：プログラム・対応する節・内容）](figures/tables/table-05.png)

表で参照しているもの：[overlap](../examples/demo/src/bin/overlap.rs)、[spawn_send](../examples/demo/src/bin/spawn_send.rs)、[cancel](../examples/demo/src/bin/cancel.rs)、[async_trait](../examples/demo/src/bin/async_trait.rs)、[deadline](../examples/demo/src/bin/deadline.rs)

## 13. テストは何を確かめているか

配布コードの中身を読んだので、次はそれを確かめるテストのほうを見ておきます。[requirements.rs](../solutions/reference/tests/requirements.rs) の10件のうち9件は `#[tokio::test]` で書かれていて、そのうち8件は第10節で見た仮想時刻で動きます。読み込み元には、`fast`（10ms）、`slow`（500ms）、`broken`（10ms、2行目が不正）の三つを持つ `FakeFetch` を使っています。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-06.png)

一つだけ、`file_fetch_reads_fixture` は本物の時計とファイルを使っています。仮想時刻のランタイムでは、実際の入出力の完了を待っている間に時計が進んでしまい、タイムアウトのほうが先に来ることがあるからです。仮想時刻は便利ですが、本物の入出力と組み合わせるときには注意が必要だということです。

## 14. 演習と事後課題

テストの性質がわかったところで、演習に移ります。授業内の演習は、この回の最後の[演習問題](#演習問題)にまとめてあります。今回の対象は `src/fetch.rs` の `fetch_one`・`fetch_all`・`fetch_until` の三つです。`Fetch` trait とその二つの実装、`FetchError`、そして `--timeout-ms` の経路（`app.rs`）は配布済みです。`starter` を配布した直後の状態では、`cargo check` は成功し、`cargo test --test requirements` は0件成功・6件失敗・4件保留になります。失敗しているのは未実装の `todo!` があるためで、配布の時点で意図したとおりの状態です。前回までの回帰テストは、すべて成功します。最初は次のように、テストを一件ずつ動かしながら進めるとよいでしょう。

```sh
cd lectures/10-async-and-final-review/exercises/starter
cargo test --locked --test requirements runs_concurrently
```

演習に入る前に、診断例にも目を通しておきます。診断例は四つあり、どれも本文の中ですでに名前を挙げたものです。各ファイルの先頭のコメントに答えが書いてあるので、まずどのエラーになるかを予測して書き留め、それからファイルを開いて答え合わせをします。

![演習と事後課題の表（列：ファイル・規則）](figures/tables/table-07.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[await_outside_async.rs](../examples/diagnostics/await_outside_async.rs)、[borrowed_future.rs](../examples/diagnostics/borrowed_future.rs)、[recursive_async.rs](../examples/diagnostics/recursive_async.rs)

予測を書いたら、次のコマンドで四つのファイルをまとめてコンパイルし、それぞれの最初のエラー行を表示して照らし合わせます。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

授業の後に取り組む事後課題では、残りの4件のテストを通したうえで、CLI に `--deadline-ms` を加えます。全体の締め切りまでに終わったファイルだけを集計し、間に合わなかったファイルの名前を標準エラーに書き出す、というものです。第12節で読んだ `fetch_until` を、CLI から使えるようにする課題だといえます。詳しくは [事後課題](../assignments/homework.md) にあります。

## 15. 総合レビュー：`logsum` の設計判断を説明する

ここで授業は後半に入り、第1〜10回の総合レビューを行います。ペアを組み、互いの `logsum`（自分の解答、または完成例）について、各回で学んだ判断をコードで示しながら説明し合います。進め方と時間配分は [総合レビューの進め方](../assignments/final-review.md) にあります。各回で何を説明し、それをどう確かめるかは、次の表のとおりです。

![総合レビュー：logsum の設計判断を説明するの表（列：回・説明すること・確かめ方）](figures/tables/table-08.png)

表の最後の行にある非同期化についても、一言添えておきます。非同期化は、いつでも正しい選択というわけではありません。ローカルのファイルを数個読んで集計するだけなら、待ちはほとんど発生しないので、順次版や rayon 版で足ります。`--timeout-ms` が意味を持つのは、ネットワーク越しのファイルシステムや、応答の遅い読み込み元が混ざっているような場面です。「どの経路を既定にするか」を理由とともに説明できれば、それも一つの立派な設計判断です。

レビューする側にも、心がけてほしいことがあります。「良かった」という感想を述べるだけでなく、要件と、実際に観察した動作とに基づいて指摘することです。また、まだ測っていない性能や、まだ作っていない機能を、出来上がったものとして扱わないようにします。

このレビューの成果物は、改善候補の一覧です。各候補には、観察した動作、期待する動作、そしてそれを確かめるためのテストの案を書きます。この一覧は第11回で要求仕様に書き直され、AIと協働して実装する題材の候補になります。最終成果物は第11〜13回で仕上げ、第13回に発表します。

## 16. まとめと今後

最後に、今回の内容を振り返っておきます。要点は次の三つです。

- `async fn` を呼ぶと Future ができる。ランタイムが `poll` して初めて動き、`.await` は「ここで譲る」印。
- 待ちを重ねるには、タスクを先に起動してから待つ。`tokio::spawn` は `thread::spawn` と同じく `Send + 'static` を要求する。`select!` は先に終わった枝だけを進め、残りを `drop` する。
- タイムアウトとキャンセルは Future の `drop`。中の状態は片付けられるが、外へ済ませた作用は戻らない。

一方で、今回は扱わなかったものもあります。`Pin` と自己参照の詳しい規則、`Stream`、`tokio::sync` のチャネルとロック、マルチスレッドのランタイムでの作業の盗み合い（work stealing）、ネットワークの入出力は、発展編で扱う内容です。

第1回から第10回までで、Rustで小さなCLIを設計し、検証し、説明するための道具がひととおりそろいました。第11回からは、ここまでで完成した `logsum` を、最終課題の出発点にします。総合レビューで挙げた改善候補を要求仕様に書き直し、AIと協働して実装し、テストと実行結果で検証して、第13回に発表します。

## 一次資料

- [The Rust Programming Language 17. Fundamentals of Asynchronous Programming](https://doc.rust-lang.org/book/ch17-00-async-await.html)：Future、`async`/`.await`、ランタイムの役割。
- [Asynchronous Programming in Rust（Async Book）](https://rust-lang.github.io/async-book/)：Future の内部、`Pin`、実行器の仕組み。
- [std::future::Future](https://doc.rust-lang.org/std/future/trait.Future.html)：`poll` の契約。
- [std::task::Wake](https://doc.rust-lang.org/std/task/trait.Wake.html)：第3節の最小のランタイムの元になった例。
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)：ランタイム、`spawn`、`select!`、キャンセル。
- [tokio::time::timeout](https://docs.rs/tokio/1.54.1/tokio/time/fn.timeout.html) と [tokio::task::spawn_blocking](https://docs.rs/tokio/1.54.1/tokio/task/fn.spawn_blocking.html)：タイムアウトとブロッキング処理の分離。
- [tokio::select!](https://docs.rs/tokio/1.54.1/tokio/macro.select.html)：枝の選び方と、キャンセル安全の一覧。
- [tokio::task::JoinSet](https://docs.rs/tokio/1.54.1/tokio/task/struct.JoinSet.html)：`join_next`・`join_all`、drop 時の abort。
- [Announcing Rust 1.75.0（async fn in traits）](https://blog.rust-lang.org/2023/12/28/Rust-1.75.0/)：trait の中の `async fn`。

## 演習問題

`logsum` に、待ち時間の上限つきの非同期の読み込みを加える。読み込み元を `Fetch` trait で差し替え、`JoinSet` で同時に読み、`timeout` と `select!` で待ちすぎないようにする。テストは Tokio の仮想時刻で動く。

### 実装の契約

`src` の他のmoduleは第9回の完成例と同じ。`fetch.rs` の `Fetch` trait・`FileFetch`・`FakeFetch`・`FetchError`・`Partial`、`--timeout-ms` の経路（`cli.rs`・`app.rs`）は配布済み。自分の第9回の解答を使ってもよい。対象は `src/fetch.rs` の三つの関数で、`Cargo.toml` には `tokio = "=1.54.1"` が加わっている。

#### fetch_one

`timeout(limit, fetcher.fetch(&name))` を `.await` し、三つの結果を `FetchError` の `Io`・`TimedOut`・`Parse` に分ける。`timeout` にはまだ `.await` していない Future を渡す。どの失敗にも `name` を残す。

#### fetch_all

`fetcher` を `Arc` で包み、各名前について `JoinSet::spawn` で `(index, fetch_one(..))` を返すタスクを先にすべて起動する。`join_all` の結果を `index` で入力の順に並べ直す。順に `.await` しない。

#### fetch_until

全体の締め切り `Instant::now() + deadline` を一度だけ計算し、`select!` で `set.join_next()` と `sleep_until(until)` を競わせる。締め切りが先なら `set` を `drop` して残りを中止する。`done` と `pending` はどちらも入力の順にする。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
