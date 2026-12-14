# 第7回 講義テキスト：コレクション・イテレータ・クロージャ

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## 本文の使い方

中心の問いは「データの変換を、所有権と処理コストを意識して組み立てられるか。」です。レベルでログを絞り、レベル別に件数を数える。読む、書き換える、所有値を取り出す走査を比較する。

この本文は授業中の参照と授業後の自習を兼ねます。すべての段落を120分で読み上げる前提ではありません。既存のPython・Javaの経験と照合し、コードを読む、実行結果を予測する、実行・コンパイルで確かめる、理由を説明する、という順に進めてください。ソースを短くすることだけを目標にせず、値の持ち主、関数の契約、失敗を扱う場所を確認します。

### 授業の配分

![授業の配分の表](figures/tables/table-01.png)

[表のテキスト版](figures/tables/table-01.md)

## 1. Vecは順序のある所有値の集まり

Vec<Record>は順序と長さを持ち、要素を所有しています。&[Record]で読むときはその列を借り、関数内でVecを新しく所有する必要はありません。抽出の結果をVec<&Record>へ集めれば、レコード内容を複製せず複数の要素への参照をまとめられます。

この結果Vecには参照を保存するための確保があり得ます。参照だから完全に確保がない、という説明にはしません。元のレコードの文字列の複製を避けることと、中間コレクションを作らないことは別の判断です。

## 2. HashMapはキーに対応する値を保持する

HashMap<Level,usize>はレベルをキー、件数を値にします。LevelにEqとHashがあるので、同じキーを識別して格納できます。entry(level).or_insert(0)は、そのキーの値がなければ0で作り、ある値への可変参照を返します。

*を使ってその値を増やせます。存在するはずと決め付けた添字アクセスと違い、初出のレベルを自然に扱えます。空入力ならmapは空です。表示に0件の項目が必要なら、表示側で既知のレベルを順に取り出し、不在を0として扱います。

![同じ列でも、取り出す値が違う。iter()：&Record：読む。元の列は残る。iter_mut()：&mut Record：要素を変更する。into_iter() on Vec：Record：所有値を消費して取り出す](figures/iteration-modes.png)

図：同じ列でも、取り出す値が違う。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

## 3. iter、iter_mut、into_iter

iterは要素への共有参照、iter_mutは可変参照、所有するVecのinto_iterは要素そのものを順に返します。この違いが、元のVecを使い続けられるか、内容を変更できるか、Stringを取り出せるかに関わります。

into_iterという名前だけで、任意の式の所有権がすべて失われると考えないでください。&Vecに対する呼び出しと、Vecそのものに対する呼び出しでは対象が違います。今回のinto_messagesは引数でVecを受け取り、その所有値を消費します。

## 4. イテレータは段階的に値を要求する

filterやmapを並べると、条件や変換の手順を合成できます。それらのアダプタは、通常、要素を要求するcollect、fold、forなどがなければ全体の処理を進めません。mapを作っただけでログがすべて変換されたと思わないようにします。

遅延評価は無限にメモリを使わないという保証ではありません。collectで巨大なVecを作れば、その分のメモリを使います。件数だけ必要なのか、後で同じ抽出結果を再利用したいのかによって、保持すべきものを決めます。

![抽出と集計で、何を保持するか。入力 &[Record]：元の所有者から借りる。select / filter：Vec<&Record>または遅延した流れ。count / fold：レベル別の件数を保持する](figures/pipeline.png)

図：抽出と集計で、何を保持するか。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

## 5. クロージャの引数と捕捉

`|record| record.level >= minimum`は、引数recordを受け取って条件のboolを返すクロージャです。minimumは外側の値を利用しています。このような利用を捕捉と呼びます。読むだけ、変更する、所有して取り込むという違いが、クロージャの呼び方や寿命に関係します。

moveを付けると捕捉する値を所有側へ取り込みますが、参照をmoveしても参照先の所有権まで得るわけではありません。また、Copyな値ならコピーされます。第9回のスレッドへ渡すクロージャでも、この区別を使います。

## 6. filterの引数が参照の参照になる場面

records.iter()が&Recordを返し、filterはその要素を借りて条件を調べるため、条件クロージャには&&Recordに相当する形が来ます。フィールドアクセスでは参照をたどるため短く書けますが、型注釈やパターンで詰まったら、各段階のItemが何かを確認します。

&を追加してコンパイラが通る形を当てるのではなく、元の要素、イテレータの要素、条件を見る参照を分けると整理できます。collectの出力型もVec<&Record>と明示し、何を集めるのか示します。

## 7. ループとfoldを同じ仕様で比較する

count_loopは、外にmapを置いてループから更新します。count_iterはmapを蓄積値としてfoldへ渡し、更新後のmapを次の反復へ返します。両者の戻り値をテストで比較し、抽出条件や初期値を変えていないことを確認します。

短い方が常に読みやすい、イテレータなら必ず高速、という採点ではありません。状態が複雑になり早期終了や詳細なエラー報告が必要なら、ループの方が意図を追いやすい場合もあります。表記を変えたときに意味が保存されたかを見ることが重要です。

## 8. HashMapの表示順を仕様にしない

HashMapをそのまま走査した順は、レベルの意味上の順番として使えません。動作例はInfo、Warn、Errorの配列を順に見て件数を取り出し、表示を安定させています。テストで無関係な順序差に失敗しないようにします。

redactはErrorのメッセージだけを置き換え、その他の内容と順序は保ちます。into_messagesは元の列の順番でStringを取り出します。何を保存し何を変更したかを、コレクションの種類とテストから説明してください。

![内部の格納順と外への表示順を分ける。HashMap：キーから値を探す。既知のレベル順：Info → Warn → Errorを指定。利用者への結果：順序が再現できる文字列](figures/stable-output.png)

図：内部の格納順と外への表示順を分ける。矢印や枠は処理または所有関係を説明するもので、特定のメモリアドレスや性能の測定結果ではありません。本文と対応する名前を指しながら読んでください。

### 小さな確認例で規則を分けて確かめる

以下の例は、個別の構文と契約を確認する独立したプログラムです。完成したツール全体の検証とは区別してください。

#### 確認例1：同じVecを借りる場合と消費する場合

<!-- standalone -->
```rust
fn main() {
    let words = vec![String::from("a"), String::from("b")];
    let lengths: Vec<_> = words.iter().map(String::len).collect();
    assert_eq!(lengths, [1, 1]);
    assert_eq!(words.len(), 2);
    let owned: Vec<_> = words.into_iter().collect();
    assert_eq!(owned, ["a", "b"]);
}
```

最初の走査はStringを借りて長さだけ読みます。その後のinto_iterはVecを消費し、要素を所有値として取り出します。wordsという元の名前を後で使う行を追加すると、診断演習と同じ所有権の問題が現れます。

#### 確認例2：変換を組み立てただけでは進まない

<!-- standalone -->
```rust
fn main() {
    let mut calls = 0;
    let values = [1, 2, 3];
    let mapped = values.iter().map(|n| { calls += 1; n * 2 });
    let output: Vec<_> = mapped.collect();
    assert_eq!(calls, 3);
    assert_eq!(output, [2, 4, 6]);
}
```

callsを変更するクロージャがmapの中へ捕捉されています。collectで要求された三つの要素についてだけ実行されます。mappedがcallsを可変に借りる間、外側から勝手に同じ変数へアクセスしようとすると借用の問題になります。観察用の状態も所有権の規則に従います。

#### 確認例3：entryで初出のキーを扱う

<!-- standalone -->
```rust
use std::collections::HashMap;
fn main() {
    let mut counts = HashMap::new();
    for key in ["INFO", "WARN", "INFO"] { *counts.entry(key).or_insert(0) += 1; }
    assert_eq!(counts.get("INFO"), Some(&2));
    assert_eq!(counts.get("ERROR"), None);
}
```

ERRORがないことと、ERRORというキーを値0で保存したことは内部的には異なります。表示で既知の全レベルを0付きで出すなら、表示側で不在を補います。この選択を集計と表示のどちらへ置くかで、mapの意味とテストが変わります。

#### 確認例4：moveは参照先まで所有するとは限らない

<!-- standalone -->
```rust
fn main() {
    let text = String::from("記録");
    let view = &text;
    let bytes = move || view.len();
    assert_eq!(bytes(), 6);
    assert_eq!(text, "記録");
}
```

moveクロージャへ入ったのは共有参照viewです。textのStringを丸ごと所有するクロージャではありません。どの変数を捕捉し、その変数の型が何かを確認すると、moveという語だけから誤った結論を出さずに済みます。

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

use std::collections::HashMap;
pub fn select(records: &[Record], minimum: Level) -> Vec<&Record> {
    records.iter().filter(|r| r.level >= minimum).collect()
}
pub fn count_loop(records: &[Record]) -> HashMap<Level, usize> {
    let mut counts = HashMap::new();
    for record in records {
        *counts.entry(record.level).or_insert(0) += 1;
    }
    counts
}
pub fn count_iter(records: &[Record]) -> HashMap<Level, usize> {
    records.iter().fold(HashMap::new(), |mut counts, record| {
        *counts.entry(record.level).or_insert(0) += 1;
        counts
    })
}
pub fn redact(records: &mut [Record]) {
    for record in records.iter_mut() {
        if record.level == Level::Error {
            record.message = String::from("[redacted]");
        }
    }
}
pub fn into_messages(records: Vec<Record>) -> Vec<String> {
    records.into_iter().map(|r| r.message).collect()
}
```

### 実装を追う順序

#### select

iterで共有参照を取り、minimum以上を残してVec<&Record>へ集める。元のRecordは複製せず、入力が保持する内容を借りる。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### count_loop

HashMapのentryで初期値0を作り、各レベルを1ずつ増やす。存在しないキーを添字で決め付けない。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### count_iter

foldの初期状態を空のHashMapとし、各反復で更新したmapを返す。loop版と意味を合わせる。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### redact

iter_mutで要素への可変参照を得る。Vecの長さを変えず、Errorのmessageだけ置き換える。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

#### into_messages

into_iterでRecordを所有値として取り出す。r.messageをムーブしてVec<String>に集める。

まず呼び出し元が用意する入力と、その所有・借用の形を確認します。次に本体が何を更新し、最後にどの値を戻すかを追ってください。戻り値を利用する側のテストを開き、仕様として期待している結果と、単にコンパイルを成立させる条件を分けて読みます。

## 10. 動作例を入口から実行する

以下は完成例の実行入口です。ライブラリの計算と入出力をどこで結んでいるかを確認します。

```rust
use lecture07_reference::*;
fn main() {
    let records = vec![
        Record::new(Level::Warn, "注意".into()),
        Record::new(Level::Info, "起動".into()),
    ];
    let counts = count_iter(&records);
    for level in [Level::Info, Level::Warn, Level::Error] {
        println!("{level:?}={}", counts.get(&level).copied().unwrap_or(0));
    }
}
```

講座ルートから次を実行します。引数と出力の詳細は[ハンズオン](hands-on.md)へ記載しています。

```sh
cargo run --locked --manifest-path lectures/07-collections-and-iterators/examples/demo/Cargo.toml
```

## 11. テストは何を確かめているか

![11. テストは何を確かめているかの表](figures/tables/table-03.png)

[表のテキスト版](figures/tables/table-03.md)

空入力、正常入力、境界や失敗を別々のケースにしています。同じ通常例を何回繰り返すかより、異なる誤実装を見付けられるかを考えます。最後の4件は配布スターターで保留にしてあり、授業内6件と分けて進めます。

### 実際のテストコード

[requirements.rs](../solutions/reference/tests/requirements.rs)では、これらの入力と期待値をコードで比較します。テスト用のunwrapは、準備した条件の下で成功を期待する指定です。外部入力の失敗を本体で無視することを推奨するものではありません。

```rust
use lecture07_reference::*;

fn sample() -> Vec<Record> {
    vec![
        Record::new(Level::Info, "a".into()),
        Record::new(Level::Warn, "b".into()),
        Record::new(Level::Error, "秘密".into()),
    ]
}
#[test]
fn threshold() {
    let data = sample();
    assert_eq!(select(&data, Level::Warn).len(), 2);
    assert_eq!(data.len(), 3);
}
#[test]
fn empty_select() {
    assert!(select(&[], Level::Info).is_empty());
}
#[test]
fn include_equal() {
    let data = sample();
    assert_eq!(select(&data, Level::Error)[0].level, Level::Error);
}
#[test]
fn loop_counts() {
    assert_eq!(count_loop(&sample()).get(&Level::Info), Some(&1));
}
#[test]
fn equivalent() {
    assert_eq!(count_loop(&sample()), count_iter(&sample()));
}
#[test]
fn repeated_level() {
    let data = vec![Record::new(Level::Warn, "x".into()); 3];
    assert_eq!(count_iter(&data).get(&Level::Warn), Some(&3));
}
#[test]
fn redact_errors() {
    let mut data = sample();
    redact(&mut data);
    assert_eq!(data[2].message, "[redacted]");
    assert_eq!(data[0].message, "a");
}
#[test]
fn owned_messages() {
    assert_eq!(into_messages(sample()), ["a", "b", "秘密"]);
}
#[test]
fn empty_counts() {
    assert!(count_iter(&[]).is_empty());
}
#[test]
fn empty_transform() {
    let mut data = Vec::new();
    redact(&mut data);
    assert!(into_messages(data).is_empty());
}
```

テストが成功しても、選んでいない入力、他OS、性能、利用者の理解度まで実証されたわけではありません。ソースの確認と設計理由の説明を組み合わせ、何を確認したかの範囲を保ちます。

## 12. 意図的なコンパイル失敗を読む

次は通常のCargoビルドから分けてある失敗例です。実行前に、拒否される場所と、元の意図をどう保って直すかを記録してください。

```rust,compile_fail,E0382
fn main(){let values=vec![String::from("a")];let out:Vec<_>=values.into_iter().collect();println!("{} {}",values.len(),out.len());}
```

期待する診断はE0382です。細かな文章はコンパイラの版で変わることがあります。エラーになった箇所だけでなく、その前の型の宣言や値の利用も確認します。

第7回のフォルダで次を実行すると、他の成果物を上書きせず診断を見られます。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

修正はコピーで行い、配布用の失敗例は残してください。エラーが消えたことだけでなく、修正後も元の要求を満たすことをテストと説明で確認します。

## 13. 演習と事後課題

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

授業内の対象を一つずつ実装し、テスト名を指定して小さく実行します。すべてのテストを削除したり、期待値を実装の誤りへ合わせたりして完了とはしません。型やシグネチャを変更すると、利用者へ何の契約変更が生じるかも説明する必要があります。

事後課題：redactでErrorだけのメッセージを[redacted]へ置き換え、into_messagesでRecordを消費してStringを取り出す。新しい集計条件を一つ追加し、中間Vecの要否を説明する。

独自テストを一つ追加し、その入力・期待値・検出する誤実装を記してください。提出物と手順は[授業内演習](../exercises/README.md)、[事後課題](../assignments/homework.md)、[提出メモ](../assignments/submission-template.md)へ整理しています。

## 14. 説明できることと、次の課題

自分の実装について、どの値を保持・借用し、どの関数が何を返し、失敗をどこで扱うかを説明します。仕様を保存した部分、表現を変えた部分、説明やテストを補った部分を分けて記すと、短縮や抽象化で意味が変わっていないかを確認できます。

今回の制約：性能の優劣は未測定。例のredactは情報漏えいを網羅的に防ぐ匿名化ではなく、条件付き書き換えの練習。

次へつながる問いは「アプリケーション構成と品質保証を扱うとき、今回の契約をどのように保持するか」です。自分のコードから一つの変更箇所を選び、影響する型・呼び出し・テストを挙げてください。

## 一次資料

- [RustまたはTokioの公式資料](https://doc.rust-lang.org/book/ch13-02-iterators.html)。本文の言語規則・標準的な使い方を確認するための資料です。
- [配布コード](../solutions/README.md)。今回の題材の具体的な仕様と実装です。公式資料の例をそのまま本課題の仕様とみなしません。
