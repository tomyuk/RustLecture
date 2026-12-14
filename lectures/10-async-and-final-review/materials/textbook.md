# 第10回 講義テキスト：非同期処理と総合レビュー

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「待ち時間のある処理をどう構成し、完成した設計をどう評価するか。」です。通信の代わりに非同期タイマーで待つ処理を使い、二つの待機の同時進行、タイムアウト、キャンセル、ブロッキング処理を確認する。

この本文は授業中の参照と授業後の自習を兼ねます。すべての段落を120分で読み上げる前提ではありません。既存のPython・Javaの経験と照合し、コードを読む、実行結果を予測する、実行・コンパイルで確かめる、理由を説明する、という順に進めてください。

### 授業の配分

| 時間 | 内容 |
| --- | --- |
| 0〜20分 | 非同期処理の考え方と実行ランタイム |
| 20〜45分 | 演習：待ち時間を持つ処理の同時実行とタイムアウト |
| 45〜65分 | キャンセル、ブロッキング処理、エラーの扱い |
| 65〜110分 | 最終成果物の発表と相互レビュー |
| 110〜120分 | 理解の確認と今後の学習課題の整理 |

## 1. 待機の重なりと、計算の並列実行

第9回では別スレッドでファイル処理を動かしました。今回は、待っている間に他の処理を進める非同期の構成を学びます。CPUを長時間使い続ける計算が、asyncを付けただけで複数コアへ分かれるわけではありません。

最終課題のファイル集計を無理に非同期化する必要はありません。教材では通信環境へ依存しないタイマーを使い、待機の仕組みそのものを観察します。実サービスへのHTTP取得や認証情報は不要です。

## 2. async fnを呼ぶとFutureができる

async fnの呼び出し結果は、処理が完了した値ではなくFutureです。Futureは、その計算がどの状態にあるかを進めるための値です。通常、作っただけでは本体は進みません。実行する側がpollを行い、準備ができていなければ待機し、再開できるときに進めます。

awaitは、そのFutureの結果が必要だという構成を表します。待機が必要なら現在のタスクは実行の機会を譲れますが、すべてのawaitが必ず中断するわけではありません。既に結果ができている場合には続けて進むこともあります。

![Futureを作ることと、実行することは違う。async fnを呼ぶ：まだ結果ではなくFutureを作る。ランタイムが実行：pollし、待機なら他の処理へ譲る。awaitの結果：完了した値または失敗を受け取る](figures/future-runtime.png)

図：Futureを作ることと、実行することは違う。

## 3. ランタイムを入口で作る

標準のfn mainはasyncではありません。本教材ではTokioのBuilderでcurrent_threadランタイムを作り、enable_timeでタイマーを有効にし、block_onへasyncブロックを渡します。内部のFutureはランタイムに実行してもらいます。

よく使われる属性マクロで入口を短く書く方法もありますが、本回はランタイムを作る部分を見える形にしています。依存はTokio 1.54.1を固定し、rt、time、test-utilの機能を指定します。最初の依存取得にはネット接続が必要な場合がありますが、教材の実行中に外部サービスへ通信しません。

## 4. 二つのFutureを順にawaitする場合との差

先に一つ目のwait_valueをawaitし、終わってから二つ目を作ってawaitすれば、待機時間は基本的に積み重なります。本例のcollect_pairは先に二つのタスクをJoinSetへ登録するため、両方が実行機会を得て待機を重ねられます。

JoinSetの結果は完了順です。値に0または1のインデックスを付け、配列の対応する位置へ保存してから返すので、出力の組は常に(3,5)になります。タスクの完了順と利用者へ約束する結果順を分ける点は第9回と共通します。

![二つの待機を先に登録して重ねる。タスク0：待機10ms：値3とインデックス0を返す。タスク1：待機20ms：値5とインデックス1を返す。JoinSetで受信：完了順を、結果の位置へ戻す](figures/overlap-waits.png)

図：二つの待機を先に登録して重ねる。

## 5. 単一スレッドでも待機を同時に進められる

current_threadでは、非同期タスクを進める主な実行スレッドは一つです。タイマーで待つタスクが実行機会を譲るので、その間に別のタスクを進められます。「同時に開始した」と「同じ瞬間にCPU上で計算した」を混同しないでください。

長い計算やブロッキングI/Oをそのスレッドへ直接置くと、他のタスクへ実行の機会が渡りにくくなります。非同期関数の形だけでは、その内側がブロッキングでないことは保証されません。何を待っているかをコードで確認します。

## 6. timeoutは協調的な処理の境界

timeoutは期限内に結果が得られなければElapsedを返すFutureを作ります。期限を過ぎたら任意のCPU計算を強制的に停止する割り込み機構ではありません。Futureが長時間実行機会を譲らなければ、期限の検査自体も遅れることがあります。

境界の瞬間に成功か失敗かを競わせるテストは、実時間のスケジューリングへ依存しやすくなります。本課題では待機10秒と期限1秒、待機1秒と期限10秒のように明確に分け、Tokioの仮想時刻で意味を確認します。

## 7. キャンセルは、何を落としたかで違う

本例でtimeoutが所有するwait_valueのFutureを落とすと、そのFutureが保持するローカルな値は破棄されます。ただし外部へ送信済みの要求や、既に書いたファイルを自動で取り消す意味ではありません。再試行が必要なら、途中までの作用と二重実行の扱いを考えます。

JoinHandleを落とすだけでは、spawnしたタスクの停止を待ったことになりません。JoinSetは保持するタスクの管理をまとめ、集合を落とした際には未完了タスクをabortしますが、その後の終了確認や資源の扱いも文脈に応じて必要です。timeout、タスクの中断、ロールバックを同じ語で済ませないでください。

## 8. ブロッキング処理と仮想時刻のテスト

blocking_sumは計算をspawn_blockingへ渡します。これはasyncの実行スレッドを占有しにくくする入口ですが、無制限のCPU並列計算に最適なワーカープールを設計したわけではありません。既に開始したブロッキング処理は、通常、abortだけで即座に止まりません。

テスト用ランタイムはstart_pausedで時刻を止め、タイマーだけが待機しているときに進めます。実際に10秒を待たずに期限の振る舞いを確認できます。ただしこのテストは実ネットワークの遅延やOSスケジューリング、実時間の性能測定の代わりにはなりません。

![期限、停止、取り消しを区別する。timeoutがElapsed：結果が期限内に得られなかった。所有するFutureをdrop：そのFutureのローカル状態を破棄。外部へ済んだ作用：自動ロールバックとは限らない](figures/cancellation-boundary.png)

図：期限、停止、取り消しを区別する。

### 小さな確認例で規則を分けて確かめる

以下の例は、個別の構文と契約を確認する独立したプログラムです。完成したツール全体の検証とは区別してください。

#### 確認例1：Futureの型を値の型と区別する

<!-- standalone -->
```rust
use std::future::Future;
async fn value() -> u32 { 7 }
fn needs_future<F: Future<Output = u32>>(_future: F) {}
fn main() { needs_future(value()); }
```

value()の結果はFutureなので、u32を要求する変数へ直接入れられません。この例ではFutureの型であることだけをコンパイラで確認し、実行していません。非同期の処理が実際に完了するテストとは別の確認です。

#### 確認例2：非同期関数でも所有権は関係する

<!-- standalone -->
```rust
use std::future::Future;
fn make(text: String) -> impl Future<Output = usize> { async move { text.len() } }
fn main() { let text = String::from("記録"); let future = make(text); drop(future); }
```

Futureは、後で必要になる値を保持することがあります。async moveへ入ったStringは、Futureを実行しないまま落としても、そこに保持された値として破棄されます。外部で既に行った作用を取り消す意味ではなく、所有している状態の後始末の話です。

#### 確認例3：成功の結果とJoinErrorを分ける

<!-- standalone -->
```rust
fn classify(result: Result<u32, &str>) -> &'static str {
    match result { Ok(_) => "task returned", Err(_) => "task failed" }
}
fn main() { assert_eq!(classify(Ok(7)), "task returned"); assert_eq!(classify(Err("panic")), "task failed"); }
```

この小例は分類の形だけを示します。実際のJoinSetはtokio::task::JoinErrorを返し、timeoutはElapsedを返します。同じErrという見た目でも、どの処理がどの種類の失敗を返したかを区別します。ネットワークの失敗までここで再現したわけではありません。

#### 確認例4：広い合計型へ、加算する前に変換する

<!-- standalone -->
```rust
fn sum(values: Vec<u32>) -> u64 { values.into_iter().map(u64::from).sum() }
fn main() { assert_eq!(sum(vec![u32::MAX, u32::MAX]), 8_589_934_590); }
```

blocking_sumの中でも、u32のまま合計してから変換せず、各入力をu64へ変えてから加算します。第1回の固定幅整数の議論が、別スレッドの処理にもそのまま残っています。u64だから無制限入力の合計まで絶対に収まるという保証ではありません。

## 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `wait_value` | tokio::time::sleepをawaitしてからvalueを返す。std::thread::sleepでは現在の実行スレッドを止めてしまう。 |
| `collect_pair` | JoinSetへ二つの待機処理を登録する。完了した順に受け取っても、インデックスで出力順を元へ戻す。JoinErrorは?で呼び出し元へ返す。 |
| `bounded_value` | timeoutへ期限とwait_valueのFutureを渡してawaitする。Elapsedを正常値7に置き換えて隠さない。 |
| `blocking_sum` | 所有するVecをspawn_blockingのクロージャへmoveし、u64へ変換して合計する。JoinHandleをawaitしてJoinErrorも返す。 |

以下は完成例のコードです。先に自分で実装したい場合は、演習の問題文とスターターの型を読み、完成後に戻って比較してください。

### lib.rsの責任

実ファイル：[src/lib.rs](../solutions/reference/src/lib.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
use std::time::Duration;
use tokio::time::{error::Elapsed, sleep, timeout};
pub async fn wait_value(value: u32, delay: Duration) -> u32 {
    sleep(delay).await;
    value
}
pub async fn collect_pair() -> Result<(u32, u32), tokio::task::JoinError> {
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn(async { (0, wait_value(3, Duration::from_millis(10)).await) });
    tasks.spawn(async { (1, wait_value(5, Duration::from_millis(20)).await) });
    let mut values = [0; 2];
    while let Some(result) = tasks.join_next().await {
        let (index, value) = result?;
        values[index] = value;
    }
    Ok((values[0], values[1]))
}
pub async fn bounded_value(delay: Duration, limit: Duration) -> Result<u32, Elapsed> {
    timeout(limit, wait_value(7, delay)).await
}
pub async fn blocking_sum(values: Vec<u32>) -> Result<u64, tokio::task::JoinError> {
    tokio::task::spawn_blocking(move || values.into_iter().map(u64::from).sum()).await
}
```

### 実装を追う順序

#### wait_value

tokio::time::sleepをawaitしてからvalueを返す。std::thread::sleepでは現在の実行スレッドを止めてしまう。

#### collect_pair

JoinSetへ二つの待機処理を登録する。完了した順に受け取っても、インデックスで出力順を元へ戻す。JoinErrorは?で呼び出し元へ返す。

#### bounded_value

timeoutへ期限とwait_valueのFutureを渡してawaitする。Elapsedを正常値7に置き換えて隠さない。

#### blocking_sum

所有するVecをspawn_blockingのクロージャへmoveし、u64へ変換して合計する。JoinHandleをawaitしてJoinErrorも返す。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use lecture10_reference::*;
fn main() {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("runtime")
        .block_on(async {
            let pair = collect_pair().await.expect("fixed tasks");
            println!("pair={pair:?}");
            let result = bounded_value(
                std::time::Duration::from_millis(20),
                std::time::Duration::from_millis(1),
            )
            .await;
            println!("timed_out={}", result.is_err());
        });
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/10-async-and-final-review/examples/demo/Cargo.toml
```

ランタイムを作るmainと、async関数の本体を区別します。仮想時刻のテストは通常の実行とは別の設定です。表示された待機の結果から、そのまま実時間の性能を断定しないでください。

## 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `wait_returns` | 待機後に値を返す | 授業内 |
| `pair_values` | 二つの結果を順序付きで返す | 授業内 |
| `overlap_waits` | 仮想時刻で待機が重なる | 授業内 |
| `times_out` | 期限超過をErrにする | 授業内 |
| `within_limit` | 期限内の値7 | 授業内 |
| `future_is_lazy` | Future作成だけでは実行しない | 授業内 |
| `blocking_values` | 別実行での合計 | 事後課題 |
| `blocking_empty` | 空列の合計0 | 事後課題 |
| `wide_sum` | u32を超える合計をu64で扱う | 事後課題 |
| `cancelled_future_drops_local_state` | timeout時にローカル状態をdrop | 事後課題 |

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture10_reference::*;

use std::time::Duration;
#[test]
fn wait_returns() {
    run(async {
        assert_eq!(wait_value(9, Duration::from_secs(1)).await, 9);
    });
}
#[test]
fn pair_values() {
    run(async {
        assert_eq!(collect_pair().await.unwrap(), (3, 5));
    });
}
#[test]
fn overlap_waits() {
    run(async {
        let start = tokio::time::Instant::now();
        collect_pair().await.unwrap();
        assert!(start.elapsed() >= Duration::from_millis(20));
        assert!(start.elapsed() < Duration::from_millis(30));
    });
}
#[test]
fn times_out() {
    run(async {
        assert!(
            bounded_value(Duration::from_secs(10), Duration::from_secs(1))
                .await
                .is_err()
        );
    });
}
#[test]
fn within_limit() {
    run(async {
        assert_eq!(
            bounded_value(Duration::from_secs(1), Duration::from_secs(10))
                .await
                .unwrap(),
            7
        );
    });
}
#[test]
fn future_is_lazy() {
    run(async {
        let start = tokio::time::Instant::now();
        let future = wait_value(1, Duration::from_secs(1));
        assert_eq!(start.elapsed(), Duration::ZERO);
        assert_eq!(future.await, 1);
    });
}
#[test]
fn blocking_values() {
    run(async {
        assert_eq!(blocking_sum(vec![1, 2, 3]).await.unwrap(), 6);
    });
}
#[test]
fn blocking_empty() {
    run(async {
        assert_eq!(blocking_sum(vec![]).await.unwrap(), 0);
    });
}
#[test]
fn wide_sum() {
    run(async {
        assert_eq!(
            blocking_sum(vec![u32::MAX, u32::MAX]).await.unwrap(),
            8_589_934_590
        );
    });
}
#[test]
fn cancelled_future_drops_local_state() {
    run(async {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        struct Probe(Arc<AtomicUsize>);
        impl Drop for Probe {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let count = Arc::new(AtomicUsize::new(0));
        let count2 = Arc::clone(&count);
        let future = async move {
            let _probe = Probe(count2);
            tokio::time::sleep(Duration::from_secs(10)).await;
        };
        assert!(
            tokio::time::timeout(Duration::from_secs(1), future)
                .await
                .is_err()
        );
        assert_eq!(count.load(Ordering::SeqCst), 1);
    });
}

fn run<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("test runtime")
        .block_on(future)
}
```

テストが成功しても、選んでいない入力、他OS、性能、利用者の理解度まで実証されたわけではありません。ソースの確認と設計理由の説明を組み合わせ、何を確認したかの範囲を保ちます。

## 12. 意図的なコンパイル失敗を読む

次は通常のCargoビルドから分けてある失敗例です。実行前に、拒否される場所と、元の意図をどう保って直すかを記録してください。

```rust,compile_fail,E0308
async fn value()->u32{7} fn main(){let n:u32=value();println!("{n}");}
```

期待する診断はE0308です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第10回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：blocking_sumをspawn_blockingで実装し、空入力とu32範囲を超える合計を確認する。キャンセルでローカルな状態が破棄されるテストの意味を説明する。最終成果物のレビューで一つ改善し、変更前後の契約と検証結果を提出する。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：ネットワークの実通信、実時間の速度測定、強制的なCPU停止は確認していない。非同期化は最終成果物の必須条件ではない。

次へつながる問いは「完成した設計の継続的な改善を扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [RustまたはTokioの公式資料](https://tokio.rs/tokio/tutorial)。本文の言語規則・標準的な使い方を確認するための資料です。
- [配布コード](../solutions/README.md)。今回の題材の具体的な仕様と実装です。公式資料の例をそのまま本課題の仕様とみなしません。
