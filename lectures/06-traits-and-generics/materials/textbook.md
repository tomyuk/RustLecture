# 第6回 講義テキスト：trait・ジェネリクス・責任分割

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第5回までのプログラムは、集計した結果を `println!` で標準出力へ書いていました。テストでは標準出力を読み取りにくく、ファイルへ書きたくなったら集計の関数ごと書き換えることになります。今回の問いは「処理の本体を、具体的な入出力から切り離すには何を共通化すればよいか」です。

Rustでの答えは trait です。trait は「この型にはこの操作がある」という約束に名前を付けたもので、Javaの interface、Pythonの `Protocol`、Rubyのダックタイピングに近い役割を持ちます。違うのは、約束を満たしているかをコンパイル時に検査すること、そして約束を使う側が「コンパイル時に型を決める」か「実行時に決める」かを選べることです。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- 必要な操作を trait として定義し、複数の型に実装できる。
- ジェネリクスと trait 境界で「どの型でも成り立つ処理」を書ける。
- 静的ディスパッチと動的ディスパッチの違いを、生成されるコードと使える場面で説明できる。
- 関連型と型引数の使い分け、dyn 互換性の条件を説明できる。
- 孤児規則に当たったとき、newtype で回避できる。

## 1. 継承の階層より、必要な操作から考える

Javaでログの出力先を差し替えるなら、`interface SummarySink { void emit(Summary s) throws IOException; }` を定義し、`FileSink` と `MemorySink` に実装させるでしょう。Rustの trait はこの interface に近く、使い方も似ています。

一方で、Rustにはクラスの継承がありません。`class FileSink extends BaseSink` のように、フィールドと実装をまとめて受け継ぐ仕組みはありません。共通の振る舞いは trait で、共通のデータは構造体のフィールドとして別の値を持つことで表します。継承の代わりに合成を使う、という設計はJavaでも推奨されてきたものですが、Rustでは言語がそれ以外の道を用意していません。

今回の題材で、本体が出力先について知る必要があるのは「集計結果を一つ受け取って書く」という操作だけです。

![本体が知るのは、出力に必要な操作。Recordの列：入出力から独立して集計。Summary：意味を持つ件数をまとめる。SummarySink::emit：メモリやWriterへ差し替える](figures/sink-boundary.png)

図1：集計は `Summary` を作るところまで。出力先は `SummarySink::emit` を実装した型が引き受ける。

PythonやRubyでは、この「必要な操作」を宣言しなくても動きます。`emit` というメソッドを持っていれば何でも渡せる、というダックタイピングです。

<!-- compare -->
```ruby
class MemorySink
  attr_reader :values
  def initialize = @values = []
  def emit(summary) = @values << summary
end

class Broken; end

def publish(counts, sink)
  sink.emit("INFO=#{counts[:info]} ERROR=#{counts[:error]}")
end

memory = MemorySink.new
publish({ info: 1, error: 0 }, memory)
p memory.values
begin
  publish({ info: 1, error: 0 }, Broken.new)
rescue NoMethodError => e
  puts "実行時に検出: #{e.class}"
end
```

`Broken` に `emit` がないことは、`publish` を実際に呼ぶまで分かりません。Rustでは `publish` の宣言に「`S` は `SummarySink` を実装していること」と書き、呼び出す前にコンパイラが検査します。

## 2. trait を定義し、型に実装する

trait の宣言にはメソッドのシグネチャを並べます。本体を書いたメソッドは既定の実装になり、実装する側が上書きしなければそれが使われます。

<!-- standalone -->
```rust
// 「一行の説明を返せる」という約束
trait Describe {
    // 実装する側が必ず書くメソッド
    fn name(&self) -> String;

    // 既定の実装。name() を使って組み立てる
    fn describe(&self) -> String {
        format!("<{}>", self.name())
    }
}

struct FileSink {
    path: String,
}

struct MemorySink;

impl Describe for FileSink {
    fn name(&self) -> String {
        format!("file:{}", self.path)
    }
}

impl Describe for MemorySink {
    fn name(&self) -> String {
        "memory".to_string()
    }
    // 既定の実装を上書きする
    fn describe(&self) -> String {
        "[テスト用のメモリ]".to_string()
    }
}

fn main() {
    let file = FileSink { path: "out.txt".into() };
    println!("{}", file.describe()); // <file:out.txt>
    println!("{}", MemorySink.describe()); // [テスト用のメモリ]
}
```

`impl Describe for FileSink` は「`FileSink` は `Describe` の約束を満たす」という宣言です。Javaの `implements` と違い、型の定義とは別の場所に書けます。後から作った trait を既存の型に実装することもできます。標準ライブラリの型に自分の trait を実装するのも、その一例です。

<!-- standalone -->
```rust
trait Shout {
    fn shout(&self) -> String;
}

// 標準の str に、自分で定義した trait を実装する
impl Shout for str {
    fn shout(&self) -> String {
        self.to_uppercase() + "!"
    }
}

fn main() {
    println!("{}", "warn".shout()); // WARN!
}
```

ただし、どの組み合わせでも実装できるわけではありません。外部の trait を外部の型に実装することは禁止されています。これは第10節の孤児規則で扱います。

## 3. ジェネリクスと trait 境界

trait の約束を使う側の書き方がジェネリクスです。`fn publish<S: SummarySink>(sink: &mut S)` の `S` は型引数で、`: SummarySink` が trait 境界です。境界は「`S` にはこの操作がある」という前提で、関数の本体はその前提にある操作だけを使えます。

<!-- standalone -->
```rust
// T には「比較できる」と「コピーできる」という境界を付ける
fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?; // 空なら None を返して終わる
    for &item in items {
        if item > best {
            // > は PartialOrd の境界があるから使える
            best = item;
        }
    }
    Some(best)
}

fn main() {
    println!("{:?}", largest(&[3, 7, 5])); // Some(7)
    println!("{:?}", largest(&[0.5, -1.0])); // Some(0.5)
    println!("{:?}", largest::<u8>(&[])); // None
}
```

境界の `PartialOrd` を外すと、`item > best` の行で E0369 になります。本体で使う操作は、すべて境界に書いてある必要があります。この規則は [missing_bound.rs](../examples/diagnostics/missing_bound.rs) で確かめられます。

よくある誤解は、ジェネリック関数の本体は「呼び出したときの型」で検査されると思い込むことです。C++のテンプレートはそれに近い動きをしますが、Rustは関数の定義の時点で、境界だけを頼りに本体を検査します。そのため、呼び出し側でエラーになるのは「境界を満たさない型を渡した」ときだけで、エラーの位置と原因が一致します。

境界が長くなったら `where` 句に分けます。意味は同じです。

<!-- standalone -->
```rust
use std::fmt::Display;

// 境界が二つの型引数にまたがるときは where 句が読みやすい
fn label_pair<K, V>(key: K, value: V) -> String
where
    K: Display,
    V: Display + PartialEq<i32>,
{
    if value == 0 {
        format!("{key}: なし")
    } else {
        format!("{key}: {value}")
    }
}

fn main() {
    println!("{}", label_pair("ERROR", 3));
    println!("{}", label_pair("WARN", 0));
}
```

境界を満たさない型を渡すと、呼び出し側で E0277 になります。メッセージは「the trait bound `String: Sink` is not satisfied」の形で、どの型がどの trait を実装していないかを直接言います（[unsatisfied_bound.rs](../examples/diagnostics/unsatisfied_bound.rs)）。

## 4. 単相化：ジェネリクスは型ごとに展開される

Rustのジェネリック関数は、使われた型ごとに別々の機械語が生成されます。`largest::<i32>` と `largest::<f64>` は、コンパイル後には別の関数です。これを単相化（monomorphization）と呼びます。

Javaのジェネリクスは型消去で実装されています。`List<String>` と `List<Integer>` は実行時には同じ `List` で、要素は `Object` として扱われます。

<!-- compare -->
```java
import java.util.*;

class Main {
    static <T extends Comparable<T>> T largest(List<T> items) {
        T best = items.get(0);
        for (T item : items) if (item.compareTo(best) > 0) best = item;
        return best;
    }

    public static void main(String[] args) {
        List<Integer> numbers = List.of(3, 7, 5);
        List<String> words = List.of("info", "warn");
        System.out.println(largest(numbers) + " " + largest(words));
        // 実行時には型引数が消えているので、二つのリストのクラスは同じ
        System.out.println(numbers.getClass() == List.of(1, 2, 3).getClass());
        System.out.println(new ArrayList<Integer>().getClass() == new ArrayList<String>().getClass());
    }
}
```

単相化の利点は、呼び出しがすべて具体的な型で解決されるので、インライン化などの最適化が効き、実行時の型検査も箱詰め（boxing）も要らないことです。`Vec<i32>` は `i32` をそのまま並べ、`Integer` のようなオブジェクトにはしません。代償は、型の数だけコードが増えてバイナリが大きくなることと、コンパイル時間が延びることです。

静的ディスパッチという言葉は、この「どの関数を呼ぶかがコンパイル時に決まる」ことを指します。

## 5. `impl Trait`：型の名前を書かずに境界だけを書く

引数の型を `impl Trait` と書くと、匿名の型引数の省略形になります。

![引数の位置のimpl Traitは、呼び出し側が型を選ぶ匿名の型引数で、ジェネリクスの省略形。戻り値の位置のimpl Traitは、関数の側が一つの具体的な型を選び、呼び出し側には境界だけを見せる。](figures/impl-trait-positions.png)

図2：引数の `impl Trait` は呼び出し側が型を選び、戻り値の `impl Trait` は関数が型を選ぶ。

<!-- standalone -->
```rust
use std::fmt::Display;

// fn show<T: Display>(value: T) とほぼ同じ意味
fn show(label: &str, value: impl Display) {
    println!("{label}: {value}");
}

fn main() {
    show("件数", 3); // i32
    show("状態", "正常"); // &str
    show("比率", 0.25); // f64
}
```

戻り値の位置に書く `impl Trait` は意味が異なります。「具体的な型は一つに決まっているが、その名前を呼び出し元へ公開しない」という宣言です。イテレータやクロージャのように、型の名前が長かったり書けなかったりするときに使います。

<!-- standalone -->
```rust
// 戻り値の具体的な型は Filter<Iter<'_, &str>, {closure}> だが、書く必要はない
fn errors<'a>(lines: &'a [&'a str]) -> impl Iterator<Item = &'a &'a str> {
    lines.iter().filter(|line| line.starts_with("ERROR"))
}

fn main() {
    let lines = ["INFO 起動", "ERROR 接続", "ERROR 書込"];
    for line in errors(&lines) {
        println!("{line}");
    }
    println!("{}", errors(&lines).count()); // 2
}
```

よくある誤解は、戻り値の `impl Trait` なら分岐ごとに別の型を返せると思い込むことです。`if` の片方で `WriterSink<File>`、もう片方で `MemorySink` を返すと、型が一つに決まらずにエラーになります（E0308）。実行時に型を選びたいときは、次節で詳しく見る `Box<dyn Trait>` を使います。

<!-- standalone -->
```rust
use std::fmt::Display;

// 分岐ごとに違う型を返すので、impl Display では書けない。Box<dyn Display> にする
fn pick(verbose: bool) -> Box<dyn Display> {
    if verbose {
        Box::new("INFO=1 WARN=0 ERROR=0") // &'static str
    } else {
        Box::new(1_usize) // usize
    }
}

fn main() {
    println!("{}", pick(true));
    println!("{}", pick(false));
}
```

![impl Trait：型の名前を書かずに境界だけを書くの表（列：書き方・型を決めるのは・一つの関数で扱える型）](figures/tables/table-02.png)

## 6. `dyn Trait`：実行時に呼び先を決める

`dyn SummarySink` は「`SummarySink` を実装した何らかの型」を表す型です。具体的な型の大きさがコンパイル時に分からないので、`&dyn`、`&mut dyn`、`Box<dyn>` のように参照やポインタの奥に置いて使います。これを trait object と呼びます。

![二つの呼び出し方の違い。publish<S>：具体的なSは呼び出しで決まる。publish_dyn：trait object経由で呼び出す。共通する契約：Summaryを受け、出力のResultを返す](figures/dispatch.png)

図3：`publish<S>` は型ごとに展開され、`publish_dyn` は一つの関数が vtable を通して呼び先を選ぶ。

trait object へのポインタは二語の大きさを持ちます。一語はデータへのポインタ、もう一語は vtable（その型が実装したメソッドの表）へのポインタです。メソッド呼び出しは vtable を一回引く間接呼び出しになります。

<!-- standalone -->
```rust
trait Sink {
    fn emit(&mut self, line: &str);
}

struct Memory(Vec<String>);
struct Counter(usize);

impl Sink for Memory {
    fn emit(&mut self, line: &str) {
        self.0.push(line.to_string());
    }
}

impl Sink for Counter {
    fn emit(&mut self, _line: &str) {
        self.0 += 1;
    }
}

fn main() {
    // 型の異なる値を、一つの Vec に入れられる
    let mut sinks: Vec<Box<dyn Sink>> = vec![Box::new(Memory(Vec::new())), Box::new(Counter(0))];
    for sink in sinks.iter_mut() {
        sink.emit("INFO=1"); // 呼び先は実行時に vtable で決まる
    }
    println!("{} sinks", sinks.len());
    println!(
        "&Memory = {} bytes, &dyn Sink = {} bytes",
        std::mem::size_of::<&Memory>(),
        std::mem::size_of::<&dyn Sink>()
    );
}
```

ジェネリクスでは `Vec<S>` の `S` は一つの型に決まるので、`Memory` と `Counter` を同じ `Vec` に入れられません。異なる型を一つのコレクションに並べる、設定ファイルの値で出力先を選ぶ、といった「実行時まで型が決まらない」場面が `dyn` の出番です。

Javaのインターフェース呼び出しは、常にこの動的ディスパッチに相当します。PythonとRubyのメソッド呼び出しは、さらに名前でメソッドを探します。Rustでは、既定は静的ディスパッチで、必要なときに `dyn` と書いて動的ディスパッチを選びます。

![dyn Trait：実行時に呼び先を決めるの表（列：観点・ジェネリクス（S: Tr）・trait object（dyn Tr））](figures/tables/table-03.png)

どちらが速いかは、呼び出しの頻度とインライン化の効果によって変わります。この講座では速度を測っていないので、選ぶ基準は「実行時に型を選ぶ必要があるか」と「型を公開したいか」に置きます。

## 7. dyn 互換性：trait object にできる trait の条件

すべての trait が `dyn` にできるわけではありません。vtable は「型ごとに一つの関数表」なので、表に載せられないメソッドを持つ trait は trait object にできません。以前は object safety と呼ばれ、現在は dyn compatibility（dyn 互換性）と呼ばれます。

代表的な条件は次の二つです。

- ジェネリックなメソッドを持たない。`fn emit_all<I: IntoIterator>(&mut self, lines: I)` は呼び出しごとに別の実体が作られるので、表に並べきれない。
- 戻り値や引数に `Self` を値として使わない。`fn clone_box(&self) -> Self` の `Self` は、`dyn` の向こうでは大きさが分からない。

違反すると E0038 になります（[generic_method_dyn.rs](../examples/diagnostics/generic_method_dyn.rs)）。直し方は二つあります。引数を具体的な型（`&[String]` など）にするか、そのメソッドに `where Self: Sized` を付けて「`dyn` 経由では呼べない」と宣言するかです。

<!-- standalone -->
```rust
trait Exporter {
    // dyn から呼べるメソッド
    fn emit(&mut self, line: &str);

    // ジェネリックなメソッドは where Self: Sized で dyn から外す
    fn emit_all<I>(&mut self, lines: I)
    where
        I: IntoIterator<Item = String>,
        Self: Sized,
    {
        for line in lines {
            self.emit(&line);
        }
    }
}

struct Console;

impl Exporter for Console {
    fn emit(&mut self, line: &str) {
        println!("{line}");
    }
}

fn main() {
    let mut console = Console;
    console.emit_all(vec!["a".to_string(), "b".to_string()]); // 具体的な型なら呼べる

    let exporter: &mut dyn Exporter = &mut console; // dyn にもできる
    exporter.emit("c");
}
```

標準ライブラリの `Clone` は `fn clone(&self) -> Self` を持つので dyn 互換ではありません。`Box<dyn Sink>` を複製したいときは、`fn clone_box(&self) -> Box<dyn Sink>` のようなメソッドを自分の trait に用意するのが定番の書き方です。

## 8. 関連型と型引数

`SummarySink` は、失敗の型を関連型 `type Error;` として持っています。

<!-- standalone -->
```rust
use std::convert::Infallible;
use std::io::{self, Write};

trait SummarySink {
    type Error; // 実装する型が一つ選ぶ
    fn emit(&mut self, line: &str) -> Result<(), Self::Error>;
}

struct Memory(Vec<String>);
struct Writer<W: Write>(W);

impl SummarySink for Memory {
    type Error = Infallible; // メモリへの追加は失敗しない
    fn emit(&mut self, line: &str) -> Result<(), Self::Error> {
        self.0.push(line.to_string());
        Ok(())
    }
}

impl<W: Write> SummarySink for Writer<W> {
    type Error = io::Error; // 書き込みは失敗しうる
    fn emit(&mut self, line: &str) -> Result<(), Self::Error> {
        writeln!(self.0, "{line}")
    }
}

// 戻り値の失敗型は S::Error。出力先ごとに違う型がそのまま残る
fn publish<S: SummarySink>(sink: &mut S) -> Result<(), S::Error> {
    sink.emit("INFO=1 WARN=0 ERROR=0")
}

fn main() {
    let mut memory = Memory(Vec::new());
    let Ok(()) = publish(&mut memory); // Err がありえないので、パターンが網羅的になる
    println!("{:?}", memory.0);

    let mut writer = Writer(io::stdout());
    if let Err(e) = publish(&mut writer) {
        eprintln!("書き込み失敗: {e}");
    }
}
```

`let Ok(()) = publish(&mut memory);` が `else` なしで書けるのは、`Result<(), Infallible>` の `Err` が作れない値だとコンパイラが知っているからです。Rust 1.100 で never 型 `!` が安定化し、`Infallible` は `!` の別名になりました。この講座の CI が固定する 1.100.1 でも、それ以前の版でも、この書き方の意味は変わりません。よくある誤解は、`Infallible` が「実行環境が絶対に故障しない」ことを保証すると思い込むことです。保証しているのは「この関数は `Err` を返す経路を持たない」という型の上の事実だけです。

型引数（`trait From<T>`）と関連型（`type Error`）の違いは、一つの型に何通り実装できるかです。

![関連型と型引数の表（列：書き方・一つの型に対する実装・例）](figures/tables/table-04.png)

出力先の失敗の型は、出力先が決まれば一つに決まります。だから関連型にしています。

関連型を持つ trait を `dyn` にするときは、関連型を固定します。`&mut dyn SummarySink` とだけ書くと、`emit` の戻り値の型が決まらないので E0191 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。`publish_dyn` が `&mut dyn SummarySink<Error = io::Error>` と書いているのはこのためです。

## 9. 標準 trait の地図

Rustの標準ライブラリは、多くの機能を trait で提供しています。自分の型に実装すると、標準の書き方が使えるようになります。

![標準 trait の地図の表（列：trait・実装すると使えるもの・derive・Python / Java で近いもの）](figures/tables/table-05.png)

`#[derive(...)]` は、フィールドがすべてその trait を実装していれば、型の各フィールドを順に使う実装を自動で書きます。`Display` を derive できないのは、利用者向けの表示形式に「正解」がないからです。

<!-- standalone -->
```rust
use std::fmt;

// フィールドがすべて比較・ハッシュ可能なので、まとめて derive できる
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Level {
    Info,
    Warn,
    Error,
}

// Display は自分で書く
impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        };
        f.write_str(text)
    }
}

fn main() {
    let mut levels = vec![Level::Error, Level::Info, Level::Warn];
    levels.sort(); // Ord の derive は宣言順で比べる
    println!("{levels:?}"); // Debug
    println!("{}", levels[2]); // Display: ERROR
    println!("{}", Level::Warn < Level::Error); // PartialOrd: true
}
```

`From` を実装すると、`Into` は自動で使えるようになります。`?` 演算子が失敗の型を変換するときに使うのも `From` です。第5回で書いた変換の仕組みが、ここで trait としてつながります。

<!-- standalone -->
```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Tag(String);

// From<&str> を実装すれば、"x".into() も使える
impl From<&str> for Tag {
    fn from(value: &str) -> Self {
        Tag(value.to_lowercase())
    }
}

// FromStr を実装すれば、parse::<Tag>() が使える。失敗の型も選べる
impl FromStr for Tag {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            Err(format!("空のタグ: {s:?}"))
        } else {
            Ok(Tag::from(s.trim()))
        }
    }
}

fn main() {
    let a: Tag = "DISK".into();
    let b = Tag::from("disk");
    assert_eq!(a, b);
    println!("{:?}", " Net ".parse::<Tag>()); // Ok(Tag("net"))
    println!("{:?}", "  ".parse::<Tag>()); // Err("空のタグ: \"  \"")
}
```

### 9.1 引数を受け取る側で `AsRef` と `Into` を使う

`From` と `FromStr` は「型を作る側」の trait でした。関数の引数で使うと、呼び出す側の書き方が広がります。

`AsRef<Path>` を境界にすると、`&str`、`String`、`PathBuf` のどれを渡しても、関数の中では `&Path` として借りられます。所有権は受け取らないので、呼び出した側の値はそのまま残ります。`impl Into<String>` を境界にすると、`&str` でも `String` でも受け取れ、関数の中で一度だけ所有する `String` に変換します。`String` を渡した場合は複製せずにそのまま移動します。

使い分けの目安は、中で借りるだけなら `AsRef`、値を構造体に保存するなど所有が必要なら `Into` です。よくある誤解は、`Into` を使えば変換の費用が消えると思い込むことです。`&str` を渡せば確保と複製は起きます。費用が消えるのは、すでに `String` を持っている呼び出し側だけです。

<!-- standalone -->
```rust
use std::path::{Path, PathBuf};

// 借りるだけ：&str、String、PathBuf のどれでも受け取れる
fn extension_of(path: impl AsRef<Path>) -> String {
    let path: &Path = path.as_ref();
    path.extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("(なし)")
        .to_string()
}

struct Label {
    text: String,
}

impl Label {
    // 所有が必要：&str なら変換し、String ならそのまま移動する
    fn new(text: impl Into<String>) -> Self {
        Label { text: text.into() }
    }
}

fn main() {
    let owned = String::from("app.log");
    let buf = PathBuf::from("/var/log/syslog");
    println!("{}", extension_of("data.csv")); // csv
    println!("{}", extension_of(&owned)); // log
    println!("{}", extension_of(&buf)); // (なし)
    println!("{owned} はまだ使える");

    let a = Label::new("disk");
    let b = Label::new(String::from("net"));
    println!("{} {}", a.text, b.text);
}
```

## 10. 孤児規則と newtype

`impl Trait for Type` を書けるのは、trait と型の少なくとも一方が自分のクレートで定義されているときだけです。これを孤児規則（orphan rule）と呼びます。`impl Display for Vec<String>` は、`Display` も `Vec` も標準ライブラリのものなので E0117 になります（[orphan.rs](../examples/diagnostics/orphan.rs)）。

![traitと型の組み合わせを四つに分ける。自分のtraitを自分の型に、自分のtraitを外部の型に、外部のtraitを自分の型に実装するのは許される。外部のtraitを外部の型に実装するのはE0117で拒否され、newtypeで包めば自分の型になる。](figures/orphan-rule.png)

図4：外部の trait を外部の型に実装したいときは、newtype で包んで「自分の型」にする。

規則の目的は、二つのクレートが同じ組み合わせを別々に実装して衝突するのを防ぐことです。Rubyでは標準の `Array` にメソッドを足すモンキーパッチが書けますが、二つのライブラリが同じ名前を足すと、後から読み込んだほうが勝ちます。

<!-- compare -->
```ruby
class Array
  def to_report = map { |x| "- #{x}" }.join("\n")
end

module OtherGem
  class ::Array
    def to_report = "（別のライブラリが上書きした）"
  end
end

puts %w[a b].to_report
```

Rustではこの衝突が起こりえないように、組み合わせの片方を自分のものにすることを求めます。外部の型に外部の trait を実装したいときは、自分の型で包みます。一つのフィールドだけを持つ構造体で包む書き方を newtype と呼びます。

<!-- standalone -->
```rust
use std::fmt;

// Vec<String> を包んだ自分の型。中身の Vec は所有する
struct Lines(Vec<String>);

impl fmt::Display for Lines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, line) in self.0.iter().enumerate() {
            writeln!(f, "{:>2}: {line}", i + 1)?;
        }
        Ok(())
    }
}

fn main() {
    let lines = Lines(vec!["起動".into(), "停止".into()]);
    print!("{lines}");
    // 中身は .0 で取り出せる。包んでも実行時のコストは増えない
    println!("{} lines", lines.0.len());
}
```

newtype は孤児規則の回避だけでなく、意味の違う値を型で区別するためにも使います。`struct UserId(u64)` と `struct OrderId(u64)` を作れば、取り違えはコンパイルエラーになります。これは第4回の「型で状態を表す」考え方と同じです。

## 11. 合成：小さな出力先を組み合わせる

継承がない代わりに、trait を実装した値を別の値の中に持つことで機能を足します。たとえば「二つの出力先へ同時に書く」出力先は、二つの出力先をフィールドに持つ構造体として書けます。

<!-- standalone -->
```rust
trait Sink {
    fn emit(&mut self, line: &str);
}

struct Memory(Vec<String>);

impl Sink for Memory {
    fn emit(&mut self, line: &str) {
        self.0.push(line.to_string());
    }
}

// 二つの出力先を持ち、両方へ書く。A と B は別の型でよい
struct Tee<A: Sink, B: Sink> {
    first: A,
    second: B,
}

impl<A: Sink, B: Sink> Sink for Tee<A, B> {
    fn emit(&mut self, line: &str) {
        self.first.emit(line);
        self.second.emit(line);
    }
}

// 接頭辞を付けてから内側へ渡す
struct Prefixed<S: Sink> {
    prefix: &'static str,
    inner: S,
}

impl<S: Sink> Sink for Prefixed<S> {
    fn emit(&mut self, line: &str) {
        self.inner.emit(&format!("{}{line}", self.prefix));
    }
}

fn main() {
    let mut sink = Tee {
        first: Memory(Vec::new()),
        second: Prefixed {
            prefix: "[copy] ",
            inner: Memory(Vec::new()),
        },
    };
    sink.emit("ERROR=1");
    println!("{:?}", sink.first.0);
    println!("{:?}", sink.second.inner.0);
}
```

`Tee<Memory, Prefixed<Memory>>` という型は長いですが、すべてコンパイル時に決まっているので、呼び出しは静的に解決されます。標準ライブラリの `BufWriter<File>` や、イテレータの `Map<Filter<...>>` も同じ組み立て方です。

配布コードの `WriterSink<W: Write>` も合成です。`WriterSink` は書き込みの方法を知らず、`Write` を実装した `W` に任せています。そのため、テストでは `Vec<u8>` を、本番では `File` を渡せます。

![出力の故障を成功に見せない。失敗するWrite：テスト用にio::Errorを返す。WriterSink：write_allのResultを渡す。publishの呼び出し元：Errを受けて判断する](figures/error-preserved.png)

図5：`WriterSink` は `write_all` の失敗をそのまま返し、判断は `publish` の呼び出し元に任せる。

PythonではこのMemory/Writer の差し替えを `typing.Protocol` で型ヒントとして書けます。ただし検査するのは mypy などの外部ツールで、実行時には何も確かめません。

<!-- compare -->
```python
import io
from typing import Protocol

class Sink(Protocol):
    def emit(self, line: str) -> None: ...

class Memory:
    def __init__(self) -> None:
        self.values: list[str] = []

    def emit(self, line: str) -> None:
        self.values.append(line)

class Writer:
    def __init__(self, stream: io.StringIO) -> None:
        self.stream = stream

    def emit(self, line: str) -> None:
        self.stream.write(line + "\n")

def publish(sink: Sink) -> None:
    sink.emit("INFO=1 WARN=0 ERROR=0")

memory, buffer = Memory(), io.StringIO()
for sink in (memory, Writer(buffer)):
    publish(sink)
print(memory.values, repr(buffer.getvalue()))
try:
    publish(42)  # 型ヒントに反するが、実行は始まる
except AttributeError as e:
    print("実行時に検出:", type(e).__name__)
```

`publish(42)` は、`emit` を呼んだ時点で初めて `AttributeError` になります。Rustの `publish(&mut 42)` は E0277 で、実行する前に止まります。

## 12. 抽象化を増やす前に、変わる場所を見付ける

trait は便利ですが、増やすほど読む場所も増えます。抽象化を足す前に、次の問いを順に当てはめます。

1. 実装が二つ以上あるか、または近いうちに必要になるか。テスト用の実装は一つに数える。
2. 選択肢の集合は閉じているか、開いているか。出力先が「メモリ・ファイル・標準出力」の三つで増えないなら、`enum Sink { Memory(..), File(..), Stdout }` と `match` で足りる。利用者が自分の出力先を足すなら trait にする。
3. 型を呼び出し元に選ばせるか、実行時に選ぶか。前者はジェネリクス、後者は `dyn`。

`enum` と trait の選び方は、表現問題（expression problem）と呼ばれる古い問題の一例です。`enum` は種類の追加に弱く操作の追加に強い。trait は種類の追加に強く操作の追加に弱い。どちらが正しいかではなく、どちらの変更が起きやすいかで選びます。

<!-- standalone -->
```rust
// 選択肢が閉じているなら、enum と match で十分なことが多い
enum Output {
    Memory(Vec<String>),
    Stdout,
}

impl Output {
    fn emit(&mut self, line: &str) {
        match self {
            Output::Memory(values) => values.push(line.to_string()),
            Output::Stdout => println!("{line}"),
        }
    }
}

fn main() {
    let mut outputs = vec![Output::Memory(Vec::new()), Output::Stdout];
    for output in &mut outputs {
        output.emit("WARN=2");
    }
    if let Output::Memory(values) = &outputs[0] {
        println!("memory: {values:?}");
    }
}
```

今回の配布コードは、テスト用のメモリと実際の `Write` の二つの実装を持ち、事後課題で利用者が出力先を足すので、trait を選んでいます。

## 13. 配布コードを読む：logsum に `summary` と `sink` を足す

第5回までの `logsum` は、読み込んだ結果の件数を `main` で直接表示していました。今回は集計を `summary` module に、出力を `sink` module に分けます。集計は入出力を一切含まず、出力先は `SummarySink` trait を実装した型が引き受けます。完成例は [solutions/reference/src/summary.rs](../solutions/reference/src/summary.rs) と [sink.rs](../solutions/reference/src/sink.rs) にあります。

![配布コードを読む：logsum に summary と sink を足すの表（列：名前・種類・役割・この回の論点）](figures/tables/table-06.png)

`Summary` の表示形式は `Display` の実装一か所にあります。`WriterSink` は `writeln!(self.0, "{summary}")` と書くだけで、形式を知りません。形式を変えるときは `Display` だけを直せば、標準出力にもファイルにもテスト用の `Vec<u8>` にも同じ形式が届きます。

`main` は、標準出力のロックを `WriterSink` で包んで `publish` に渡します。

```rust
let summary = Summary::from_parsed(&parsed);
// 標準出力のロックを取ってから WriterSink に渡す。ロックは sink と同じ期間だけ保持される。
let mut sink = WriterSink(io::stdout().lock());
publish(&summary, &mut sink).context("結果を書き出せませんでした")?;
```

`publish` が返す `io::Error` は、第5回の `anyhow` の `context` で文脈を足されて `main` から返ります。出力先が `MemorySink` なら失敗の型は `Infallible` で、`context` を呼ぶ必要もありません。失敗の型が出力先ごとに違ってよいのは、関連型 `Error` のおかげです。

`publish` でよくある誤りは、戻り値を `io::Result<()>` に固定することです。そうすると `MemorySink` のように `io::Error` を返さない出力先が使えなくなります。`S::Error` と書けば、出力先が選んだ失敗の型がそのまま呼び出し元に届きます。

`WriterSink::emit` でよくある誤りは、`let _ = writeln!(...); Ok(())` と失敗を捨てることです。ディスクがいっぱいのときやパイプの相手が先に終了したときに、出力が欠けたまま成功として終わってしまいます。事後課題の `sink_errors_reach_caller` がこれを見つけます。

```sh
cargo run --locked --manifest-path lectures/06-traits-and-generics/examples/demo/Cargo.toml -- shared/data/invalid.log --skip
cargo run --locked --manifest-path lectures/06-traits-and-generics/examples/demo/Cargo.toml --bin static_dyn
```

動作例には、本文の節に対応する実行プログラムが四つあります。

![配布コードを読む：logsum に summary と sink を足すの表（列：プログラム・対応する節・内容）](figures/tables/table-07.png)

表で参照しているもの：[impl_trait](../examples/demo/src/bin/impl_trait.rs)、[static_dyn](../examples/demo/src/bin/static_dyn.rs)、[std_traits](../examples/demo/src/bin/std_traits.rs)、[newtype](../examples/demo/src/bin/newtype.rs)

## 14. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。第3〜5回のテストは `tests/lesson03.rs` から `tests/lesson05.rs` に残っています。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-08.png)

`sink_errors_reach_caller` は、テストの中で必ず失敗する出力先 `BrokenSink` を定義し、`publish` にそのまま渡しています。ライブラリを変更せずに出力先を足せること、つまり trait で境界を切った効果そのものを確かめるテストです。

`memory_sink_records_publish` の `let Ok(()) = publish(&sample(), &mut sink);` は、`MemorySink` の `Error` が `Infallible` だからコンパイルできます。第8節で見たとおり、`Infallible` の `Err` は作れない値なので、`Ok(())` だけでパターンが網羅的になります。

## 15. 演習・事後課題・設計課題

授業内の演習は この回の最後の[演習問題](#演習問題)にあります。`starter` の初期状態では、`cargo check` は成功し、`requirements` のテストは0件成功・6件失敗・4件保留になります。trait と型の定義は配布済みで、`summary.rs` と `sink.rs` の関数とメソッドが `todo!` になっています。

```sh
cd lectures/06-traits-and-generics/exercises/starter
cargo test --locked summary_counts_levels
```

診断例は五つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-09.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[generic_method_dyn.rs](../examples/diagnostics/generic_method_dyn.rs)、[orphan.rs](../examples/diagnostics/orphan.rs)、[missing_bound.rs](../examples/diagnostics/missing_bound.rs)、[unsatisfied_bound.rs](../examples/diagnostics/unsatisfied_bound.rs)

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は `publish_dyn` を使うテストを通すことと、件数だけを保存する出力先を利用者側（テストファイル）で追加することです。ライブラリを変更せずに追加できたことを差分で示します。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題は、要求文だけを渡す演習です。出力形式（`--format text|kv`）と出力先（`--out FILE`）を選べるようにする、という要求を、`Summary` を変えずに `SummarySink` の実装を足す形で設計します。受け入れ条件は、バイナリを外から起動して出力と終了コードを確かめるテスト（`exercises/design/acceptance.rs`）として配布します。関数のシグネチャ、型、自分のテストは自分で決めます。手順と評価の観点は [設計課題の説明](#設計課題) にあります。

## 16. まとめと次回

今回の要点は三つです。

- trait は必要な操作の約束。境界を書けば、本体はその操作だけで書け、検査は定義の時点で済む。
- ジェネリクスは型ごとに展開される静的ディスパッチ、`dyn` は vtable による動的ディスパッチ。実行時に型を選ぶ必要があるときに `dyn` を使う。
- 失敗の型のように「実装が一つに決める型」は関連型にする。`dyn` にするときは関連型を固定する。

今回扱わなかったものもあります。ジェネリックな関連型（GAT）、trait のスーパートレイトとアップキャスト、`async fn` を含む trait（第10回で触れます）、`Any` による実行時の型判定は、発展編の内容です。

次回はクロージャとイテレータです。`impl Iterator<Item = &Record>` という戻り値の型を第5節で書きました。`Iterator` は今回の地図にあった標準 trait の一つで、`map` や `filter` はその既定の実装です。クロージャ自身も `Fn`・`FnMut`・`FnOnce` という trait を実装した値として扱います。

## 一次資料

- [The Rust Programming Language 10.2 Defining Shared Behavior with Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)：trait の定義、既定の実装、trait 境界、`impl Trait`。
- [The Rust Programming Language 18.2 Using Trait Objects to Abstract over Shared Behavior](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)：`dyn Trait` と動的ディスパッチ。
- [The Rust Programming Language 20.2 Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)：関連型、newtype による孤児規則の回避。
- [The Rust Reference: Traits（Dyn compatibility）](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)：dyn 互換性の正式な条件。
- [The Rust Reference: Trait and lifetime bounds](https://doc.rust-lang.org/reference/trait-bounds.html)：境界と `where` 句。
- [Rust API Guidelines: Interoperability](https://rust-lang.github.io/api-guidelines/interoperability.html)：公開する型に実装しておくべき標準 trait。
- [std::convert::Infallible](https://doc.rust-lang.org/std/convert/enum.Infallible.html)：失敗しない変換と never 型。

## 演習問題

`logsum` に `summary` と `sink` module を足す。件数の集計を入出力から切り離し、出力先を `SummarySink` trait で差し替えられるようにする。テストではメモリに、CLIでは標準出力に、同じ `publish` を通して書く。

### 実装の契約

`src/line.rs`・`model.rs`・`error.rs`・`parse.rs` は第5回の完成例と同じ。自分の第5回の解答を使ってもよい。`src/summary.rs` と `src/sink.rs` は型と trait の定義だけが配布済みで、関数とメソッドの本体が `todo!` になっている。

#### from_records

`Summary::from_records` は記録の列を借りて、レベル別の件数を数える。`match` には `Level` の全バリアントを書き、`_` でまとめない。`from_parsed` は構造体更新記法で `rejected` だけを足す。

#### fmt

`Summary` の `Display` は `INFO=1 WARN=0 ERROR=2 rejected=1` の一行。改行は含めず、改行は出力先が足す。`total` は受け付けた行だけの合計。

#### emit

`MemorySink::emit` は `*summary` で値を複製して `written` に積み、`Ok(())` を返す（`Error = Infallible`）。`WriterSink::emit` は `writeln!` の結果をそのまま返し、失敗を捨てない。

#### publish

`publish<S: SummarySink>` は `sink.emit` を呼ぶだけで、戻り値の失敗の型は `S::Error`。0件の集計も出力する。`publish_dyn` は `&mut dyn SummarySink<Error = io::Error>` を受け取る。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の5つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 設計課題

`logsum` の出力に、形式と出力先の選択を加える。集計（`Summary`）は変えずに、`SummarySink` の実装を足すことで対応する。

#### 要求

- `logsum PATH [--skip] [--format text|kv] [--out FILE]` の形で受け取る。`PATH` の後のオプションは順不同。
- `--format text`（既定）は今と同じ一行（`INFO=1 WARN=0 ERROR=2 rejected=1`）。`--format kv` は `info=1`・`warn=0`・`error=2`・`rejected=1` の四行。
- `--out FILE` を付けると、標準出力に書くのと同じ内容を `FILE` にも書く（既存なら上書き）。標準出力への出力はなくさない。
- `FILE` を作れない（ディレクトリがないなど）ときは、入力を読む前に失敗にする。終了コード1、標準エラーに `FILE` を含む理由、標準出力には何も書かない。
- 使い方の誤り（`PATH` がない、知らない形式、`--out` に値がない）は終了コード2で、標準出力には何も書かない。

形式ごとに `SummarySink` の実装を作るか、一つの実装に形式を持たせるか、二つの出力先へ書くのを新しい型（たとえば二つの出力先を持つ型）で表すか、出力先を `dyn SummarySink` で選ぶかジェネリクスで選ぶかは自分で決める。

#### 受け入れ条件

[design/acceptance.rs](../exercises/design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストは一時ディレクトリに入力を作り、バイナリを起動して、標準出力・標準エラー・終了コードと、`--out` で書かれたファイルの中身だけを確かめる。

```sh
cd lectures/06-traits-and-generics/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

![受け入れ条件の表（列：テスト・確かめる振る舞い）](figures/tables/table-10.png)

加えて、自分で作った `SummarySink` の実装それぞれに、`Vec<u8>` へ書かせて中身を確かめる単体テストを書く。二つの出力先へ書く型を作った場合は、片方が失敗したときの振る舞いを確かめるテストも書く（失敗する `Write` を自作すればよい）。

#### 提出物

- 実装と、受け入れテスト5件・自作テストの実行結果。
- 設計メモ（A4一枚程度）：出力先の選び方を二案以上比べ、選んだ理由。比べる観点は、三つ目の形式（たとえば CSV）を足すときに書く量、`dyn` にしたときに関連型 `Error` をどう固定したか、片方の出力先が失敗したときにもう片方へ書いた内容をどう扱うか。

#### 評価の観点

![評価の観点の表（列：観点・配点・基準）](figures/tables/table-11.png)

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
