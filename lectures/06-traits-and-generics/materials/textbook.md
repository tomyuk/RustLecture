# 第6回 講義テキスト：trait・ジェネリクス・責任分割

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「具体的な実装から処理を切り離し、何を共通化するか。」です。ログの集計結果を、メモリ、バイト列、ファイルへ出力する。集計を変えずに出力先を差し替える。

この本文は授業中の参照と授業後の自習を兼ねます。すべての段落を120分で読み上げる前提ではありません。既存のPython・Javaの経験と照合し、コードを読む、実行結果を予測する、実行・コンパイルで確かめる、理由を説明する、という順に進めてください。

### 授業の配分

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | エラー処理のレビュー |
| 15〜40分 | trait、実装、ジェネリクス、trait境界 |
| 40〜65分 | 関連型、静的・動的ディスパッチ、オブジェクトの所有 |
| 65〜105分 | 演習：結果の出力先を差し替える |
| 105〜120分 | 抽象化の必要性と範囲のレビュー |

## 1. 継承階層より、必要な操作から考える

本体が必要としているのは「Summaryを渡して出力する」という操作です。ファイル名、Vecの内部、具体的なログの表示方法まで本体に教える必要はありません。traitは、利用側が必要な振る舞いを宣言するために使えます。

Javaのinterfaceは理解の助けになりますが、Rustのtraitはクラス継承そのものではありません。データは構造体に持たせ、振る舞いをtraitで表し、WriterSink<W>のように別の値を中へ持つ合成で構成します。抽象化のためだけに大きな階層を作らないでください。

## 2. traitとimplの宣言を読む

SummarySinkには関連型Errorとemitメソッドがあります。emitは&mut selfで出力先の状態を変更でき、&Summaryで集計結果を読むだけです。成功ならOk(())、失敗ならその出力先のErrorを返します。

MemorySinkは値をVecへ保存し、WriterSinkはWriteを満たす値へバイト列を書きます。各implは、同じ操作名を持っていても、内部の保存方法まで同じにする必要はありません。利用側へ約束した結果と失敗の意味を守ります。

![本体が知るのは、出力に必要な操作。Recordの列：入出力から独立して集計。Summary：意味を持つ件数をまとめる。SummarySink::emit：メモリやWriterへ差し替える](figures/sink-boundary.png)

図：本体が知るのは、出力に必要な操作。

## 3. ジェネリクスとtrait境界

publish<S: SummarySink>は、呼び出し時に具体的なSを選ぶ関数です。Sが必要な操作を持つことを境界で宣言しているため、本体ではemitを呼べます。何でも受け取る無制限な型変数ではありません。

具体型ごとにコードが生成される静的ディスパッチは、最適化に役立つ場合があります。一方、型ごとの生成量が増える場合もあり、実行速度が常に有利と断定する教材ではありません。まず、必要な操作を型が保証しているかを確認します。

## 4. 関連型は、実装が選ぶ型を表す

S::Errorは、Sという出力先の実装が選んだ失敗の型です。MemorySinkはInfallibleを使い、このAPIの成功・失敗の契約として通常の回復可能な失敗を返さないことを表します。WriterSinkはio::Errorで書き込み失敗を伝えます。

Infallibleだからメモリ不足などの実行環境の問題まで起きない、という意味ではありません。Resultで表す契約の話です。また、同じ出力先の型ごとにErrorが一つ決まることと、任意のエラー型を呼び出し側が自由に指定するジェネリック引数とは役割が異なります。

![二つの呼び出し方の違い。publish<S>：具体的なSは呼び出しで決まる。publish_dyn：trait object経由で呼び出す。共通する契約：Summaryを受け、出力のResultを返す](figures/dispatch.png)

図：二つの呼び出し方の違い。

## 5. Writeを合成して入出力を試す

WriterSink<W: Write>はファイルに限定しません。Vec<u8>もWriteを実装するため、出力されたバイト列を実ファイルなしで比較できます。独自に必ず失敗するWriteを実装すれば、故障したディスクなどへ依存せず失敗の伝播を確かめられます。

writeは一度で全バイトを書き込むとは限らないので、本例ではwrite_allを使います。ただしwrite_allの成功だけで、電源断でもデータが失われない永続化を保証するわけではありません。必要ならflushやsync_allなど、契約に応じた追加の扱いを考えます。

## 6. dyn Traitと実行時の差し替え

publish_dynはtrait objectへの参照を受け取ります。呼び出す具体的な実装を実行時に決める必要があるときに使えます。関連型Errorはこの入口ではio::Errorと指定しているため、ErrorがInfallibleのMemorySinkをそのまま渡す入口ではありません。

Box<dyn SummarySink<Error=io::Error>>にすれば、異なる具体型の所有値を同じ種類の箱として保持できます。&mut dynなら既存の出力先を借りるだけです。dynと書いたら必ずヒープ確保する、という理解は不正確です。

## 7. 集計と表示形式を分ける

Summaryはinfo、warn、errorという意味を持つ件数です。renderはそれを決めた順の文字列へ変えます。集計の段階で特定のファイルへ書き込むと、計算のテストまでファイルへ依存します。二つを分けると、集計の境界ケースと出力の失敗を別々に確かめられます。

表示の変更がすべての呼び出しへ影響する必要があるかも検討します。今回の追加出力先は、Summaryを受け取って別の表示や保存を選べます。ただし件数の計算規則を勝手に変更すると、同じtraitの実装としての意味がずれます。

## 8. 抽象化を増やす前に、変化する場所を見付ける

本例で差し替えたいのは出力先です。すべての小さな関数をtraitへ変える必要はありません。データを増やす変更、集計条件を変える変更、出力先を変える変更がそれぞれどこへ及ぶかを差分で確認します。

テスト用実装は本番の振る舞いを完全に再現するものではありません。MemorySinkの成功は、ファイル書き込みや永続化の成功を示しません。何の依存を外して、何の失敗を別に確認したかを説明してください。

![出力の故障を成功に見せない。失敗するWrite：テスト用にio::Errorを返す。WriterSink：write_allのResultを渡す。publishの呼び出し元：Errを受けて判断する](figures/error-preserved.png)

図：出力の故障を成功に見せない。

### 小さな確認例で規則を分けて確かめる

以下の例は、個別の構文と契約を確認する独立したプログラムです。完成したツール全体の検証とは区別してください。

#### 確認例1：必要な操作だけを境界へ置く

<!-- standalone -->
```rust
trait Label { fn label(&self) -> &'static str; }
struct Memory;
impl Label for Memory { fn label(&self) -> &'static str { "memory" } }
fn describe<T: Label>(value: &T) -> &'static str { value.label() }
fn main() { assert_eq!(describe(&Memory), "memory"); }
```

describeはMemory固有のフィールドを知らず、Labelという操作だけを要求しています。新しい実装を増やしてもこの関数の処理を変える必要はありません。ただし本当に差し替える必要がある場所かを先に考え、すべての関数へ型変数を増やす方法にはしません。

#### 確認例2：同じWriteを、メモリでも使う

<!-- standalone -->
```rust
use std::io::Write;
fn emit(out: &mut impl Write) -> std::io::Result<()> { out.write_all(b"INFO=1\n") }
fn main() {
    let mut bytes = Vec::new();
    emit(&mut bytes).unwrap();
    assert_eq!(bytes, b"INFO=1\n");
}
```

Vec<u8>へ書くことで出力内容を正確に比較できます。この成功を、ファイルの永続化や端末の表示まで確認したことにはしません。WriterSinkはこのWriteを合成しているため、同じ集計結果を異なる境界へ渡せます。

#### 確認例3：trait objectの所有と借用

<!-- standalone -->
```rust
trait Value { fn get(&self) -> u32; }
struct Fixed(u32);
impl Value for Fixed { fn get(&self) -> u32 { self.0 } }
fn read(value: &dyn Value) -> u32 { value.get() }
fn main() {
    let fixed = Fixed(3);
    assert_eq!(read(&fixed), 3);
    let boxed: Box<dyn Value> = Box::new(Fixed(7));
    assert_eq!(read(boxed.as_ref()), 7);
}
```

&dyn Valueは既存の値を借りて呼ぶ形です。Box<dyn Value>は具体型の値を所有する箱です。動的な呼び出しという点は共通でも、誰が値を保持するかが違います。dynを使うことと、所有する箱を作ることを一つの操作だと考えないでください。

#### 確認例4：関連型で失敗の契約を指定する

<!-- standalone -->
```rust
trait Sink { type Error; fn write(&mut self) -> Result<(), Self::Error>; }
struct Memory;
impl Sink for Memory { type Error = std::convert::Infallible; fn write(&mut self) -> Result<(), Self::Error> { Ok(()) } }
fn send<S: Sink>(sink: &mut S) -> Result<(), S::Error> { sink.write() }
fn main() { assert!(send(&mut Memory).is_ok()); }
```

実装が選ぶErrorをS::Errorとして利用側へ返しています。この入口は、すべての実装のエラーを文字列へ潰していません。必要なら最上位で共通のエラーへ変換できますが、どの層で判断材料を失うかを考えて変換します。

## 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `summarize` | RecordのLevelを数えてSummaryにまとめる。出力先やI/O失敗をこの計算へ持ち込まない。 |
| `publish` | S: SummarySinkという境界を使い、集計した値をemitへ渡す。戻り値の失敗型はS::Errorで、出力先ごとの型を維持する。 |
| `publish_dyn` | dyn SummarySink<Error=io::Error>を受け取り、集計とemitの呼び出しは同じにする。動的な呼び出しで何を固定する必要があるかを読む。 |

以下は完成例のコードです。先に自分で実装したい場合は、演習の問題文とスターターの型を読み、完成後に戻って比較してください。

### lib.rsの責任

実ファイル：[src/lib.rs](../solutions/reference/src/lib.rs)。型の宣言、引数、戻り値、失敗を返す場所を、本文の説明と照合します。

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    Info,
    Warn,
    Error,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub level: Level,
    pub message: String,
}
impl Record {
    pub fn new(level: Level, message: String) -> Self {
        Self { level, message }
    }
    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

use std::io::{self, Write};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}
impl Summary {
    pub fn render(&self) -> String {
        format!(
            "INFO={} WARN={} ERROR={}\n",
            self.info, self.warn, self.error
        )
    }
}
pub trait SummarySink {
    type Error;
    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error>;
}
#[derive(Default)]
pub struct MemorySink {
    pub values: Vec<String>,
}
impl SummarySink for MemorySink {
    type Error = std::convert::Infallible;
    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error> {
        self.values.push(summary.render());
        Ok(())
    }
}
pub struct WriterSink<W: Write>(pub W);
impl<W: Write> SummarySink for WriterSink<W> {
    type Error = io::Error;
    fn emit(&mut self, summary: &Summary) -> Result<(), Self::Error> {
        self.0.write_all(summary.render().as_bytes())
    }
}
pub fn summarize(records: &[Record]) -> Summary {
    let mut result = Summary {
        info: 0,
        warn: 0,
        error: 0,
    };
    for record in records {
        match record.level {
            Level::Info => result.info += 1,
            Level::Warn => result.warn += 1,
            Level::Error => result.error += 1,
        }
    }
    result
}
pub fn publish<S: SummarySink>(records: &[Record], sink: &mut S) -> Result<(), S::Error> {
    sink.emit(&summarize(records))
}
pub fn publish_dyn(
    records: &[Record],
    sink: &mut dyn SummarySink<Error = io::Error>,
) -> io::Result<()> {
    sink.emit(&summarize(records))
}
```

### 実装を追う順序

#### summarize

RecordのLevelを数えてSummaryにまとめる。出力先やI/O失敗をこの計算へ持ち込まない。

#### publish

S: SummarySinkという境界を使い、集計した値をemitへ渡す。戻り値の失敗型はS::Errorで、出力先ごとの型を維持する。

#### publish_dyn

dyn SummarySink<Error=io::Error>を受け取り、集計とemitの呼び出しは同じにする。動的な呼び出しで何を固定する必要があるかを読む。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use lecture06_reference::*;
fn main() {
    let data = vec![Record::new(Level::Warn, "注意".into())];
    let mut sink = MemorySink::default();
    publish(&data, &mut sink).expect("メモリへの出力");
    print!("{}", sink.values[0]);
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/06-traits-and-generics/examples/demo/Cargo.toml
```

## 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `empty_summary` | 空入力の0件表示 | 授業内 |
| `memory_output` | MemorySinkの内容 | 授業内 |
| `repeated_output` | 複数出力の保存 | 授業内 |
| `writer_output` | Writerのバイト列 | 授業内 |
| `error_propagates` | 出力失敗の伝播 | 授業内 |
| `count_warn` | Warnだけの集計 | 授業内 |
| `dynamic_sink` | dynへの借用 | 事後課題 |
| `boxed_sink` | Boxで所有する出力先 | 事後課題 |
| `real_file` | 実ファイルの内容 | 事後課題 |
| `changed_format_sink` | 新しい出力形式の追加 | 事後課題 |

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture06_reference::*;

fn sample() -> Vec<Record> {
    vec![
        Record::new(Level::Info, "a".into()),
        Record::new(Level::Error, "b".into()),
    ]
}
#[test]
fn empty_summary() {
    assert_eq!(summarize(&[]).render(), "INFO=0 WARN=0 ERROR=0\n");
}
#[test]
fn memory_output() {
    let mut sink = MemorySink::default();
    publish(&sample(), &mut sink).unwrap();
    assert_eq!(sink.values, ["INFO=1 WARN=0 ERROR=1\n"]);
}
#[test]
fn repeated_output() {
    let mut sink = MemorySink::default();
    publish(&[], &mut sink).unwrap();
    publish(&[], &mut sink).unwrap();
    assert_eq!(sink.values.len(), 2);
}
#[test]
fn writer_output() {
    let mut sink = WriterSink(Vec::new());
    publish(&sample(), &mut sink).unwrap();
    assert_eq!(sink.0, b"INFO=1 WARN=0 ERROR=1\n");
}
#[test]
fn error_propagates() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("blocked"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert!(publish(&[], &mut WriterSink(Broken)).is_err());
}
#[test]
fn count_warn() {
    assert_eq!(summarize(&[Record::new(Level::Warn, "x".into())]).warn, 1);
}
#[test]
fn dynamic_sink() {
    let mut sink = WriterSink(Vec::new());
    publish_dyn(&sample(), &mut sink).unwrap();
    assert_eq!(sink.0, b"INFO=1 WARN=0 ERROR=1\n");
}
#[test]
fn boxed_sink() {
    let mut sink: Box<dyn SummarySink<Error = std::io::Error>> = Box::new(WriterSink(Vec::new()));
    assert!(publish_dyn(&[], sink.as_mut()).is_ok());
}
#[test]
fn real_file() {
    let dir = TempDir::new();
    let path = dir.0.join("out");
    let mut sink = WriterSink(std::fs::File::create(&path).unwrap());
    publish(&sample(), &mut sink).unwrap();
    drop(sink);
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "INFO=1 WARN=0 ERROR=1\n"
    );
}
#[test]
fn changed_format_sink() {
    struct Counts(Vec<usize>);
    impl SummarySink for Counts {
        type Error = std::convert::Infallible;
        fn emit(&mut self, s: &Summary) -> Result<(), Self::Error> {
            self.0.push(s.info + s.warn + s.error);
            Ok(())
        }
    }
    let mut sink = Counts(vec![]);
    publish(&sample(), &mut sink).unwrap();
    assert_eq!(sink.0, [2]);
}

struct TempDir(std::path::PathBuf);
impl TempDir {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "rustlecture-{}-{}-{}",
            std::process::id(),
            n,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
```

テストが成功しても、選んでいない入力、他OS、性能、利用者の理解度まで実証されたわけではありません。ソースの確認と設計理由の説明を組み合わせ、何を確認したかの範囲を保ちます。

## 12. 意図的なコンパイル失敗を読む

次は通常のCargoビルドから分けてある失敗例です。実行前に、拒否される場所と、元の意図をどう保って直すかを記録してください。

```rust,compile_fail,E0191
trait Sink{type Error;fn emit(&mut self)->Result<(),Self::Error>;}fn bad(_: &mut dyn Sink){} fn main(){}
```

期待する診断はE0191です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第6回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：publish_dynを実装し、関連型を指定したtrait objectを使う。さらに件数だけ保存する出力先を追加する。出力先追加のために集計関数を修正しなかったことを差分で説明する。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：汎用の依存性注入基盤や永続化保証は作らない。速度比較は未測定。Infallibleは実行環境の無故障保証ではない。

次へつながる問いは「コレクション・イテレータ・クロージャを扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [RustまたはTokioの公式資料](https://doc.rust-lang.org/book/ch10-02-traits.html)。本文の言語規則・標準的な使い方を確認するための資料です。
- [配布コード](../solutions/README.md)。今回の題材の具体的な仕様と実装です。公式資料の例をそのまま本課題の仕様とみなしません。
