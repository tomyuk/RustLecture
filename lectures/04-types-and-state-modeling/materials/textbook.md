# 第4回 講義テキスト：型によるデータと状態の表現

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「許されない状態を、型によって作りにくくできるか。」です。ログをRecordとLevelで表し、処理の進行状態をJobStateへまとめる。空の完了結果と未完了を区別する。

この本文は授業中の参照と授業後の自習を兼ねます。すべての段落を120分で読み上げる前提ではありません。既存のPython・Javaの経験と照合し、コードを読む、実行結果を予測する、実行・コンパイルで確かめる、理由を説明する、という順に進めてください。ソースを短くすることだけを目標にせず、値の持ち主、関数の契約、失敗を扱う場所を確認します。

### 授業の配分

![授業の配分の表](figures/tables/table-01.png)

[表のテキスト版](figures/tables/table-01.md)

## 1. フラグと任意の値を並べると何が起きるか

running、finished、resultという別々の変数で処理状態を表すと、実行中なのに完了結果がある、未完了なのに完了フラグだけtrueなど、意味が矛盾する組合せを作れてしまいます。条件分岐で毎回守る方法もありますが、読み手がすべての更新箇所を確認する負担が大きくなります。

型で状態ごとの必要なデータをまとめると、少なくともその型を使う範囲では作れない組合せを増やせます。ただし型を導入しただけで業務全体の正しさが保証されるわけではありません。

## 2. structは意味のあるデータをまとめる

Recordはlevelとmessageを持つ構造体です。第1回の位置だけに意味があるタプルから進め、フィールド名で何を持つかを読めるようにします。Record { level, message }は値の構築、record.messageはフィールドへのアクセスです。

本回では学習のためフィールドを公開しています。そのため空のmessageを持つRecordも作れます。「型があるので不正なログを一切作れない」とは言えません。入力の検証は第5回、公開範囲で構築経路を絞る設計は第8回で扱います。

![状態ごとに必要なデータを持つ。Pending / Running：完了件数を持たない。Done { count }：0件も正常な完了結果。Failed { reason }：失敗理由のStringを持つ](figures/state-data.png)

図：状態ごとに必要なデータを持つ。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

## 3. implと関連関数・メソッド

Record::newは関連関数です。引数にselfがなく、Recordという型から呼びます。一方、record.is_error()は既にある値を対象にするメソッドで、&selfで読みます。&selfなので、その呼び出しだけでmessageのStringを奪うことはありません。

newという名前に、言語が特別な検証規則を与えているわけではありません。本例のnewは受け取った内容をまとめるだけです。検証付き生成が必要なら、その仕様に応じた引数と戻り値を別途設計します。

## 4. enumは状態と、その状態のデータをまとめる

JobStateはPending、Running、Done { count }、Failed { reason }を持ちます。Doneだけが件数を持ち、Failedだけが理由を持ちます。一つの値が同時にRunningとDoneになる表現を避けられます。

enumは整数のラベル集だけではありません。選択肢ごとに異なるデータを持てる点が重要です。Failedの理由を別のグローバル変数へ保存する代わりに、失敗という状態と一緒に運べます。

![状態追加で確認したい場所。enumへ状態を追加：新しい選択肢が増える。全状態を明示するmatch：未対応ならコンパイラが指摘。_でまとめるmatch：追加後も意図どおりか人が確認](figures/match-exhaustive.png)

図：状態追加で確認したい場所。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

## 5. matchで必要な場合分けを確認する

matchは上からパターンを照合し、選んだ腕の式を結果にします。Done { count }では件数を取り出し、Done { .. }では中身を使わず形だけを確かめられます。&JobStateを受け取る本例でcountを読むと参照になるので、usizeを返すときに*countで値をコピーします。

全状態を明示してラベルを付けるstate_labelでは、状態を追加したときの未対応をコンパイラに検出してもらえます。一方、_で残りを受ける関数では追加しても診断が出ない場合があります。網羅的な処理と意図的なまとめ方を区別します。

## 6. Optionで不在とゼロを分ける

completed_countがNoneを返すのは、完了件数という結果を持たない状態です。Done { count: 0 }ならSome(0)です。第1回の空入力の最大値と同じく、0を特殊な未完了値として代用すると意味が失われます。

Optionを使っても、呼び出し側がunwrapを無条件に呼べば不在でパニックになり得ます。matchやif letで存在する場合の処理を明示してください。固定の完了例についてテスト内で取り出すことと、外部状態を決め付けることは違います。

## 7. if letは一つの形に注目する

Failedのreasonだけを表示したいならif letが便利です。全状態の処理を書く必要がないときに読みやすくなります。ただし、書かなかった状態を自動で適切に処理する仕組みではありません。完了・失敗とも利用者へ説明すべき入口ならmatchを使う方が明確なことがあります。

借用した状態からreasonを読むのか、状態そのものを消費してStringを取り出すのかも確認します。パターンマッチはデータを取り出すため、所有権の受け渡しにも関係します。

## 8. 型で消せる矛盾と、まだ残る遷移の問題

このenumは、同時に実行中かつ完了というデータの組合せを減らします。しかし、公開された値を自由に代入できるならPendingからDoneへ直接変えることも、DoneからRunningへ戻すこともできます。許される遷移まで型が完全に強制しているわけではありません。

今回の演習では状態の表現を学びます。実運用で遷移規則を守るには、公開メソッドに変更を集める、内部状態を隠す、型状態パターンを使うなど別の設計が必要です。表現の改善と完全な業務保証を混同しないでください。

![未完了と0件の完了は違う。Pending：completed_count → None。Done { count: 0 }：completed_count → Some(0)。Done { count: 7 }：completed_count → Some(7)](figures/absence-zero.png)

図：未完了と0件の完了は違う。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

### 小さな確認例で規則を分けて確かめる

以下の例は、個別の構文と契約を確認する独立したプログラムです。完成したツール全体の検証とは区別してください。

#### 確認例1：データ付きenumを参照から読む

<!-- standalone -->
```rust
enum State { Pending, Done { count: usize } }
fn count(state: &State) -> Option<usize> {
    match state { State::Done { count } => Some(*count), State::Pending => None }
}
fn main() {
    let state = State::Done { count: 0 };
    assert_eq!(count(&state), Some(0));
    assert_eq!(count(&State::Pending), None);
}
```

&Stateを照合しているので、取り出したcountは参照として読めます。usizeはCopyなので*countによって整数の値を戻せます。stateを消費する必要はありません。一方、Stringの理由を値として取り出したい場合は同じ操作でコピーできないため、借用して表示するか、状態を消費するかを選びます。

#### 確認例2：関連関数とメソッドを区別する

<!-- standalone -->
```rust
struct Record { message: String }
impl Record {
    fn new(message: String) -> Self { Self { message } }
    fn bytes(&self) -> usize { self.message.len() }
}
fn main() {
    let record = Record::new(String::from("記録"));
    assert_eq!(record.bytes(), 6);
    assert_eq!(record.message, "記録");
}
```

Record::newは値を作る入口で、record.bytesは既存の値を読むメソッドです。Selfはこのimplの対象型Recordを表します。メソッドの&selfは借用なので、戻った後もmessageを使えます。newという名前自体には入力検証の特別な規則はありません。

#### 確認例3：一つの状態だけに注目する

<!-- standalone -->
```rust
enum State { Pending, Failed { reason: String } }
fn main() {
    let state = State::Failed { reason: String::from("入力不正") };
    if let State::Failed { reason } = &state { println!("{reason}"); }
    let other = State::Pending;
    assert!(matches!(other, State::Pending));
}
```

if letはFailedの場合だけの表示です。Pendingが来ても表示しないことが意図に合っているかを確認します。&stateを照合しているのでreasonは借りて読んでいます。失敗理由を所有する値として別の場所へ移す場合とは違います。

#### 確認例4：完了を作る場所を集める

<!-- standalone -->
```rust
#[derive(Debug, PartialEq)]
enum State { Running, Done(usize) }
fn finish(rows: &[u32]) -> State { State::Done(rows.len()) }
fn main() {
    let before = State::Running;
    let after = finish(&[]);
    assert!(matches!(before, State::Running));
    assert_eq!(after, State::Done(0));
}
```

完了の件数を作る処理を関数に置くと、その計算をテストできます。ただし公開enumの値を自由に作れる限り、この関数を経ずにDoneを作ることも可能です。補助関数があることと、唯一の生成経路を強制していることを分けて説明してください。

## 9. 今回のAPIを一つずつ読む

![9. 今回のAPIを一つずつ読むの表](figures/tables/table-02.png)

[表のテキスト版](figures/tables/table-02.md)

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

#[derive(Debug, PartialEq, Eq)]
pub enum JobState {
    Pending,
    Running,
    Done { count: usize },
    Failed { reason: String },
}
pub fn state_label(state: &JobState) -> &'static str {
    match state {
        JobState::Pending => "pending",
        JobState::Running => "running",
        JobState::Done { .. } => "done",
        JobState::Failed { .. } => "failed",
    }
}
pub fn completed_count(state: &JobState) -> Option<usize> {
    match state {
        JobState::Done { count } => Some(*count),
        _ => None,
    }
}
pub fn finish(records: &[Record]) -> JobState {
    JobState::Done {
        count: records.len(),
    }
}
```

### 実装を追う順序

#### state_label

参照で状態を読み、全状態をmatchする。文字列リテラルを返すので所有するStringを作らない。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### completed_count

DoneのcountだけSomeで返す。0も正常な完了件数なのでNoneへ置き換えない。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### finish

引数レコード列の長さをDoneのデータにする。Pending等のフラグと件数を別に持たない。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use lecture04_reference::*;
fn main() {
    let records = vec![Record::new(Level::Info, "起動".into())];
    let state = finish(&records);
    println!(
        "state={} count={:?}",
        state_label(&state),
        completed_count(&state)
    );
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/04-types-and-state-modeling/examples/demo/Cargo.toml
```

## 11. テストは何を確かめているか

![11. テストは何を確かめているかの表](figures/tables/table-03.png)

[表のテキスト版](figures/tables/table-03.md)

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture04_reference::*;

#[test]
fn pending_label() {
    assert_eq!(state_label(&JobState::Pending), "pending");
}
#[test]
fn running_label() {
    assert_eq!(state_label(&JobState::Running), "running");
}
#[test]
fn count_is_not_zero_sentinel() {
    assert_eq!(completed_count(&JobState::Pending), None);
    assert_eq!(completed_count(&JobState::Done { count: 0 }), Some(0));
}
#[test]
fn finish_empty() {
    assert_eq!(finish(&[]), JobState::Done { count: 0 });
}
#[test]
fn finish_records() {
    assert_eq!(
        finish(&[Record::new(Level::Info, "起動".into())]),
        JobState::Done { count: 1 }
    );
}
#[test]
fn done_label() {
    assert_eq!(state_label(&JobState::Done { count: 2 }), "done");
}
#[test]
fn failed_label() {
    assert_eq!(
        state_label(&JobState::Failed {
            reason: "入力不正".into()
        }),
        "failed"
    );
}
#[test]
fn failed_has_no_count() {
    assert_eq!(
        completed_count(&JobState::Failed { reason: "x".into() }),
        None
    );
}
#[test]
fn failed_reason_preserved() {
    let state = JobState::Failed {
        reason: "再試行".into(),
    };
    if let JobState::Failed { reason } = state {
        assert_eq!(reason, "再試行")
    } else {
        panic!("wrong state")
    }
}
#[test]
fn nonzero_count() {
    assert_eq!(completed_count(&JobState::Done { count: 7 }), Some(7));
}
```

テストが成功しても、選んでいない入力、他OS、性能、利用者の理解度まで実証されたわけではありません。ソースの確認と設計理由の説明を組み合わせ、何を確認したかの範囲を保ちます。

## 12. 意図的なコンパイル失敗を読む

次は通常のCargoビルドから分けてある失敗例です。実行前に、拒否される場所と、元の意図をどう保って直すかを記録してください。

```rust,compile_fail,E0004
enum State{Pending,Done} fn label(s:State)->&'static str{match s{State::Pending=>"pending"}} fn main(){let _=label(State::Done);}
```

期待する診断はE0004です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第4回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：Failedのラベルと件数の扱いを完成させる。その後Cancelledという状態を自分で追加し、matchの修正箇所と追加テストを記録する。既存4件だけで追加状態の検証が済んだとは扱わない。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：公開フィールドの入力妥当性や、状態間の遷移規則までは強制していない。型状態パターンは発展内容。

次へつながる問いは「エラー処理と入力境界を扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [RustまたはTokioの公式資料](https://doc.rust-lang.org/book/ch06-00-enums.html)。本文の言語規則・標準的な使い方を確認するための資料です。
- [配布コード](../solutions/README.md)。今回の題材の具体的な仕様と実装です。公式資料の例をそのまま本課題の仕様とみなしません。
