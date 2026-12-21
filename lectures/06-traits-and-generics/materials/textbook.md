# 第6回 講義テキスト：trait・ジェネリクス・責任分割

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第5回までのプログラムは、集計した結果を、`println!`で直接標準出力に書いていました。この書き方には不便な点があります。テストの中で標準出力の内容を読み取るのは難しいですし、結果をファイルに書きたくなったら、集計の関数ごと書き換えなければなりません。集計という処理の本体と、どこに出力するかという入出力の具体的な話とが、一つにくっついてしまっているからです。そこで今回は、「処理の本体を、具体的な入出力から切り離すには、何を共通にすればよいか」という問いを考えます。

Rustでのこの問いへの答えが、traitです。traitは、「この型には、この操作がある」という約束に名前を付けたもので、Javaのinterface、Pythonの`Protocol`、Rubyのダックタイピングに近い役割を持っています。ただし、違う点もあります。一つは、型がその約束を満たしているかどうかを、コンパイルの時点で検査すること。もう一つは、約束を使う側が、具体的な型を「コンパイル時に決める」か「実行時に決める」かを選べることです。

この本文も、授業中の参照と授業後の自習を兼ねています。各節のコード例は、そのまま単独でコンパイルして実行できるようにしてあります。授業の時間配分は次のとおりです。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- 必要な操作を trait として定義し、複数の型に実装できる。
- ジェネリクスと trait 境界で「どの型でも成り立つ処理」を書ける。
- 静的ディスパッチと動的ディスパッチの違いを、生成されるコードと使える場面で説明できる。
- 関連型と型引数の使い分け、dyn 互換性の条件を説明できる。
- 孤児規則に当たったとき、newtype で回避できる。

## 1. 継承の階層より、必要な操作から考える

traitの文法に入る前に、出力先を差し替えるという問題を、ほかの言語ならどう解くかを考えてみます。Javaであれば、`interface SummarySink { void emit(Summary s) throws IOException; }`のようなインターフェースを定義し、`FileSink`と`MemorySink`にそれを実装させるでしょう。Rustのtraitは、このinterfaceに近いもので、使い方もよく似ています。

一方で、Rustには、クラスの継承がありません。`class FileSink extends BaseSink`のように、フィールドと実装をまとめて受け継ぐ仕組みはないのです。その代わり、共通の振る舞いはtraitで表し、共通のデータは、構造体のフィールドとして別の値を持つことで表します。継承の代わりに合成を使う、という設計は、Javaでも以前から推奨されてきたものですが、Rustでは、言語がそもそもそれ以外の道を用意していない、ということになります。

では、今回の題材で、集計の本体が出力先について知っておく必要があるのは何でしょうか。それは、「集計結果を一つ受け取って、それを書く」という操作だけです。ファイルに書くのか、メモリに残すのかといった具体的なことは、本体が知る必要はありません。

![本体が知るのは、出力に必要な操作。Recordの列：入出力から独立して集計。Summary：意味を持つ件数をまとめる。SummarySink::emit：メモリやWriterへ差し替える](figures/sink-boundary.png)

図1：集計は `Summary` を作るところまで。出力先は `SummarySink::emit` を実装した型が引き受ける。

PythonやRubyでは、この「必要な操作」をわざわざ宣言しなくても、プログラムは動きます。`emit`というメソッドを持っていれば、何でも渡せてしまう、という、いわゆるダックタイピングです。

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

このコードでは、`Broken`に`emit`がないことが、`publish`を実際に呼び出すまで分かりません。これに対してRustでは、`publish`の宣言に「`S`は`SummarySink`を実装していること」と書いておき、関数を呼び出す前の段階で、コンパイラがそれを検査します。

## 2. trait を定義し、型に実装する

それでは、実際にtraitを定義してみましょう。traitの宣言には、メソッドのシグネチャを並べます。このとき、本体まで書いたメソッドは既定の実装になり、実装する側が上書きしなければ、その既定の実装が使われます。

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

このコードの`impl Describe for FileSink`は、「`FileSink`は`Describe`の約束を満たしている」という宣言です。Javaの`implements`と違うのは、型を定義した場所とは別の場所に書ける、という点です。そのため、後から作ったtraitを、すでにある型に実装することもできます。標準ライブラリの型に、自分で定義したtraitを実装する、というのも、その一例です。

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

ただし、どんな組み合わせでも実装できるわけではありません。外部で定義されたtraitを、外部で定義された型に実装することは、禁止されています。これについては、10章の孤児規則で扱います。

## 3. ジェネリクスと trait 境界

2章では、traitを定義して型に実装する側を見ました。今度は、そのtraitの約束を使う側を見ていきます。約束を使う側の書き方が、ジェネリクスです。たとえば`fn publish<S: SummarySink>(sink: &mut S)`の`S`は型引数で、その後ろの`: SummarySink`がtrait境界です。境界は、「`S`にはこの操作がある」という前提を表していて、関数の本体では、その前提に含まれている操作だけを使えます。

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

試しに、このコードの境界から`PartialOrd`を外してみると、`item > best`の行でE0369というエラーになります。本体で使う操作は、すべて境界に書いてある必要があるのです。この規則は、[missing_bound.rs](../examples/diagnostics/missing_bound.rs)で確かめられます。

よくある誤解は、ジェネリックな関数の本体は、「呼び出したときの型」に基づいて検査される、と思い込むことです。C++のテンプレートはそれに近い動きをしますが、Rustは、関数を定義した時点で、境界だけを頼りに本体を検査します。そのため、呼び出す側でエラーになるのは、「境界を満たさない型を渡した」ときだけで、エラーが出る場所とその原因とが、きちんと一致します。

境界が長くなってきたら、`where`句に分けて書くこともできます。意味は同じです。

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

では、境界を満たさない型を渡すとどうなるでしょうか。その場合は、呼び出した側でE0277というエラーになります。メッセージは「the trait bound `String: Sink` is not satisfied」という形で、どの型が、どのtraitを実装していないのかを、そのまま教えてくれます（[unsatisfied_bound.rs](../examples/diagnostics/unsatisfied_bound.rs)）。

境界が、本体と呼び出し側のそれぞれに何を求めているのかを、図にまとめておきます。

![fn largestのシグネチャにある境界PartialOrd + Copyは、本体と呼び出し側の両方を縛る。本体は境界にある操作だけを使え、PartialOrdを外すと比較が使えずE0369になる。呼び出し側は境界を満たす型だけを渡せ、満たさない型を渡すとE0277になる。](figures/bound-contract.png)

図2：境界は、本体が使える操作と、呼び出し側が渡せる型の両方を決める約束になる。

## 4. 単相化：ジェネリクスは型ごとに展開される

3章で、ジェネリックな関数はいろいろな型に対して使える、ということを見ました。では、そうした関数は、実際にはどのような形で実行されているのでしょうか。

Rustのジェネリックな関数は、使われた型ごとに、別々の機械語が生成されます。たとえば、`largest::<i32>`と`largest::<f64>`は、コンパイルされた後では、まったく別の関数になっています。これを単相化（monomorphization）と呼びます。

これに対して、Javaのジェネリクスは、型消去という方法で実装されています。`List<String>`も`List<Integer>`も、実行時には同じ`List`で、要素は`Object`として扱われます。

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

単相化の利点は、すべての呼び出しが具体的な型で解決されるので、インライン化などの最適化がよく効き、実行時の型検査も、値を箱に詰める（boxing）処理も要らない、ということです。たとえば`Vec<i32>`は、`i32`の値をそのまま並べて持っていて、Javaの`Integer`のようなオブジェクトにはしません。その代わりに、使われる型の数だけコードが増えるので、バイナリが大きくなり、コンパイルにかかる時間も延びる、という代償があります。

Rustの単相化とJavaの型消去を、図で並べてみます。

![Rustでは一つのlargestの定義から、i32用とf64用のように型ごとに別の機械語が生成され、Vec<i32>はi32をそのまま並べる。Javaのジェネリクスは型消去で、実行時のコードは一つ、要素はObjectとして扱われ、List<Integer>は整数を箱に詰めて参照で並べる。](figures/monomorphization.png)

図3：Rust は使われた型ごとに関数を作る。Java は型引数を消して、一つのコードを共有する。

なお、静的ディスパッチという言葉は、このように、「どの関数を呼び出すかが、コンパイルの時点で決まる」ことを指しています。

## 5. `impl Trait`：型の名前を書かずに境界だけを書く

ジェネリクスの書き方には、もう少し短い形もあります。それが`impl Trait`です。ただし、`impl Trait`は、書く位置によって意味が変わるので注意が必要です。まずは図で、その違いを確かめておきます。

![引数の位置のimpl Traitは、呼び出し側が型を選ぶ匿名の型引数で、ジェネリクスの省略形。戻り値の位置のimpl Traitは、関数の側が一つの具体的な型を選び、呼び出し側には境界だけを見せる。](figures/impl-trait-positions.png)

図4：引数の `impl Trait` は呼び出し側が型を選び、戻り値の `impl Trait` は関数が型を選ぶ。

まず、引数の型を`impl Trait`と書く場合です。これは、名前のない型引数を使ったジェネリクスの省略形になります。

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

一方、戻り値の位置に書く`impl Trait`は、意味が違います。こちらは、「具体的な型は一つに決まっているが、その名前を呼び出し元には公開しない」という宣言です。イテレータやクロージャのように、型の名前がとても長かったり、そもそも名前を書けなかったりするときに使います。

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

ここでよくある誤解は、戻り値に`impl Trait`と書いておけば、分岐ごとに違う型を返せる、と思い込むことです。たとえば、`if`の片方で`WriterSink<File>`を、もう片方で`MemorySink`を返そうとすると、型が一つに決まらないので、エラー（E0308）になります。実行時に型を選びたいときは、次の6章で詳しく見る`Box<dyn Trait>`を使います。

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

ここまでに出てきた書き方を、型を決めるのは誰か、という観点で整理すると、次の表のようになります。

![impl Trait：型の名前を書かずに境界だけを書くの表（列：書き方・型を決めるのは・一つの関数で扱える型）](figures/tables/table-02.png)

## 6. `dyn Trait`：実行時に呼び先を決める

5章の最後に、実行時に型を選びたいときは`Box<dyn Trait>`を使う、と書きました。この章では、その`dyn`を詳しく見ていきます。

`dyn SummarySink`は、「`SummarySink`を実装している、何らかの型」を表す型です。具体的な型が何なのかがコンパイルの時点では分からないので、その大きさも分かりません。そのため、`&dyn`、`&mut dyn`、`Box<dyn>`のように、参照やポインタの奥に置いて使います。このような値を、trait objectと呼びます。ジェネリクスを使った`publish<S>`と、trait objectを使った`publish_dyn`との違いを、図で比べてみましょう。

![二つの呼び出し方の違い。publish<S>：具体的なSは呼び出しで決まる。publish_dyn：trait object経由で呼び出す。共通する契約：Summaryを受け、出力のResultを返す](figures/dispatch.png)

図5：`publish<S>` は型ごとに展開され、`publish_dyn` は一つの関数が vtable を通して呼び先を選ぶ。

図にあるvtableについて説明しておきます。trait objectへのポインタは、二語の大きさを持っています。一語目はデータへのポインタで、二語目はvtable、つまり、その型が実装しているメソッドの表へのポインタです。メソッドを呼び出すときには、このvtableを一回引いてから呼び出す、間接呼び出しになります。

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

このコードのように、ジェネリクスでは`Vec<S>`の`S`は一つの型に決まってしまうので、`Memory`と`Counter`を同じ`Vec`に入れることはできません。異なる型の値を一つのコレクションに並べたい場合や、設定ファイルの値によって出力先を選びたい場合のように、「実行時になるまで型が決まらない」場面で、`dyn`の出番になります。

ほかの言語と比べると、Javaのインターフェースの呼び出しは、常にこの動的ディスパッチに相当します。PythonやRubyのメソッド呼び出しは、さらに、名前でメソッドを探すところから始めます。これに対してRustでは、既定は静的ディスパッチで、必要なときにだけ`dyn`と書いて、動的ディスパッチを選びます。両者の違いを、表にまとめておきます。

![dyn Trait：実行時に呼び先を決めるの表（列：観点・ジェネリクス（S: Tr）・trait object（dyn Tr））](figures/tables/table-03.png)

では、どちらのほうが速いのでしょうか。それは、呼び出しの頻度や、インライン化がどれだけ効くかによって変わります。この講座では、速度を測っていないので、選ぶ基準は、「実行時に型を選ぶ必要があるかどうか」と「型を公開したいかどうか」に置きます。

## 7. dyn 互換性：trait object にできる trait の条件

6章で、`dyn`を使えば実行時に型を選べることを見ました。ただし、どんなtraitでも`dyn`にできるわけではありません。vtableは、「型ごとに一つの関数の表」なので、その表に載せることができないメソッドを持つtraitは、trait objectにできないのです。この条件は、以前はobject safetyと呼ばれていて、現在はdyn compatibility（dyn互換性）と呼ばれています。

代表的な条件は、次の二つです。

- ジェネリックなメソッドを持たない。たとえば `fn emit_all<I: IntoIterator>(&mut self, lines: I)` のようなメソッドは、呼び出されるたびに、`I` の型ごとに別々の実体が作られる。そのため、一つの表に並べきることができない。
- 戻り値や引数に、`Self` を値として使わない。たとえば `fn clone_box(&self) -> Self` の `Self` は、`dyn` の向こう側では、その大きさが分からない。

これらの条件に違反すると、E0038というエラーになります（[generic_method_dyn.rs](../examples/diagnostics/generic_method_dyn.rs)）。直し方は二つあります。引数を、`&[String]`などの具体的な型にするか、そのメソッドに`where Self: Sized`を付けて、「このメソッドは`dyn`経由では呼べない」と宣言するかです。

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

この条件を知っていると、標準ライブラリの`Clone`が`dyn`にできない理由も分かります。`Clone`は`fn clone(&self) -> Self`を持っているので、二つ目の条件に違反しているのです。ですから、`Box<dyn Sink>`を複製したいときは、`fn clone_box(&self) -> Box<dyn Sink>`のようなメソッドを、自分のtraitに用意するのが定番の書き方になっています。

## 8. 関連型と型引数

ここまでは、traitのメソッドを中心に見てきました。traitには、メソッドのほかに、型を持たせることもできます。今回の`SummarySink`も、失敗の型を、関連型`type Error;`として持っています。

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

このコードの`let Ok(()) = publish(&mut memory);`は、`else`を付けずに書けています。これは、`Result<(), Infallible>`の`Err`が、作ることのできない値だと、コンパイラが知っているからです。なお、Rust 1.100でnever型`!`が安定化し、`Infallible`は`!`の別名になりました。この講座のCIが固定している1.100.1でも、それ以前の版でも、この書き方の意味は変わりません。よくある誤解は、`Infallible`が「実行環境が絶対に故障しない」ことを保証している、と思い込むことです。`Infallible`が保証しているのは、「この関数には`Err`を返す経路がない」という、型の上での事実だけです。

traitが型を受け取る方法には、`trait From<T>`のような型引数と、`type Error`のような関連型の二つがあります。この二つの違いは、一つの型に対して、何通りの実装ができるか、という点にあります。

![関連型と型引数の表（列：書き方・一つの型に対する実装・例）](figures/tables/table-04.png)

出力先の失敗の型は、出力先が決まれば、一つに決まります。ファイルに書く出力先なら`io::Error`、メモリに書く出力先なら`Infallible`、というようにです。だから、ここでは関連型にしています。

関連型を持つtraitを`dyn`にするときには、その関連型を固定する必要があります。`&mut dyn SummarySink`とだけ書くと、`emit`の戻り値の型が決まらないので、E0191というエラーになります（[rejected.rs](../examples/diagnostics/rejected.rs)）。配布コードの`publish_dyn`が、`&mut dyn SummarySink<Error = io::Error>`と書いているのは、このためです。

## 9. 標準 trait の地図

ここまでで、traitを自分で定義する方法を見てきました。ここで少し視点を変えて、標準ライブラリにすでに用意されているtraitを見渡しておきます。Rustの標準ライブラリは、多くの機能をtraitの形で提供していて、それを自分の型に実装すると、標準の書き方が使えるようになります。

![標準 trait の地図の表（列：trait・実装すると使えるもの・derive・Python / Java で近いもの）](figures/tables/table-05.png)

表の三列目にあるとおり、多くのtraitは`#[derive(...)]`で実装できます。`derive`は、型のフィールドがすべてそのtraitを実装していれば、各フィールドの実装を順に使うような実装を、自動で書いてくれるものです。一方、`Display`をderiveできないのは、利用者向けの表示の形式に、決まった「正解」がないからです。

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

また、`From`を実装すると、`Into`は自動的に使えるようになります。そして、第5回で学んだ`?`演算子が、失敗の型を変換するときに使っていたのも、この`From`でした。第5回で書いた変換の仕組みが、ここでtraitとしてつながるわけです。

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

ここまでに見た`From`や`FromStr`は、「型を作る側」のtraitでした。同じような変換のtraitを、関数の引数のほうで使うと、呼び出す側が書ける形を広げることができます。

たとえば、`AsRef<Path>`を境界にしておくと、`&str`、`String`、`PathBuf`のどれを渡しても、関数の中では`&Path`として借りることができます。所有権は受け取らないので、呼び出した側の値は、そのまま残ります。一方、`impl Into<String>`を境界にすると、`&str`でも`String`でも受け取ることができ、関数の中で一度だけ、所有する`String`に変換します。このとき、`String`を渡した場合には、複製せずにそのまま移動します。

使い分けの目安としては、関数の中で借りるだけなら`AsRef`、値を構造体に保存するなど、所有することが必要なら`Into`です。ここでよくある誤解は、`Into`を使えば変換のコストが消える、と思い込むことです。`&str`を渡した場合には、メモリの確保と複製がちゃんと起きます。コストが消えるのは、すでに`String`を持っている呼び出し側の場合だけです。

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

2章の終わりで、どんな組み合わせでもtraitを実装できるわけではない、と書きました。ここで、その規則を詳しく見ておきます。

`impl Trait for Type`と書けるのは、traitと型の、少なくとも一方が、自分のクレートで定義されているときだけです。これを孤児規則（orphan rule）と呼びます。たとえば、`impl Display for Vec<String>`は、`Display`も`Vec`も標準ライブラリのものなので、E0117というエラーになります（[orphan.rs](../examples/diagnostics/orphan.rs)）。traitと型の組み合わせを四つに分けて、どれが許されるのかを図で確かめておきましょう。

![traitと型の組み合わせを四つに分ける。自分のtraitを自分の型に、自分のtraitを外部の型に、外部のtraitを自分の型に実装するのは許される。外部のtraitを外部の型に実装するのはE0117で拒否され、newtypeで包めば自分の型になる。](figures/orphan-rule.png)

図6：外部の trait を外部の型に実装したいときは、newtype で包んで「自分の型」にする。

この規則の目的は、二つのクレートが、同じ組み合わせの実装を別々に書いてしまい、それが衝突するのを防ぐことです。Rubyでは、標準の`Array`に自分でメソッドを足す、いわゆるモンキーパッチが書けます。しかし、二つのライブラリが同じ名前のメソッドを足してしまうと、後から読み込んだほうが勝ってしまいます。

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

Rustでは、このような衝突がそもそも起こらないように、組み合わせの片方を、自分のものにすることを求めているわけです。そこで、外部の型に外部のtraitを実装したいときは、その型を自分の型で包みます。フィールドを一つだけ持つ構造体で包むこの書き方を、newtypeと呼びます。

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

newtypeは、孤児規則を回避するためだけでなく、意味の違う値を、型で区別するためにも使われます。たとえば、`struct UserId(u64)`と`struct OrderId(u64)`を作っておけば、どちらも中身は`u64`でも、二つを取り違えるとコンパイルエラーになります。これは、第4回で学んだ「型で状態を表す」考え方と同じです。

## 11. 合成：小さな出力先を組み合わせる

1章で、Rustには継承がないので、合成を使うと書きました。ここで、その合成を具体的に見てみます。Rustでは、traitを実装した値を、別の値の中にフィールドとして持つことで、機能を足していきます。たとえば、「二つの出力先へ同時に書く」という出力先は、二つの出力先をフィールドに持つ構造体として書けます。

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

このコードの`Tee<Memory, Prefixed<Memory>>`という型は長いですが、すべてがコンパイルの時点で決まっているので、呼び出しは静的に解決されます。標準ライブラリの`BufWriter<File>`や、イテレータの`Map<Filter<...>>`なども、同じような組み立て方をしています。

配布コードの`WriterSink<W: Write>`も、合成の一つです。`WriterSink`自身は書き込みの方法を知らず、`Write`を実装した`W`に、それを任せています。そのおかげで、テストでは`Vec<u8>`を、本番では`File`を渡すことができます。また、`WriterSink`は、書き込みに失敗したときも、その失敗を自分で処理せず、呼び出し元へそのまま返します。

![出力の故障を成功に見せない。失敗するWrite：テスト用にio::Errorを返す。WriterSink：write_allのResultを渡す。publishの呼び出し元：Errを受けて判断する](figures/error-preserved.png)

図7：`WriterSink` は `write_all` の失敗をそのまま返し、判断は `publish` の呼び出し元に任せる。

Pythonでも、このメモリとWriterの差し替えを、`typing.Protocol`を使って型ヒントとして書くことができます。ただし、それを検査するのはmypyなどの外部のツールで、実行時には何も確かめません。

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

このコードの`publish(42)`は、`emit`を呼び出した時点で、初めて`AttributeError`になります。これに対して、Rustで`publish(&mut 42)`と書けば、E0277のエラーになり、実行する前に止まります。

## 12. 抽象化を増やす前に、変わる場所を見付ける

ここまでで、traitを使って処理を共通化する、いろいろな方法を見てきました。traitは便利ですが、増やせば増やすほど、コードを読むときに見なければならない場所も増えていきます。ですから、抽象化を足す前に、本当にそれが必要かどうかを考えることが大切です。

そのために、次の問いを順に当てはめます。

1. 実装が二つ以上あるか、あるいは近いうちに必要になるか。このとき、テスト用の実装も一つとして数える。
2. 選択肢の集合が閉じているのか、開いているのか。出力先が「メモリ・ファイル・標準出力」の三つだけで、それ以上増えないのであれば、`enum Sink { Memory(..), File(..), Stdout }` と `match` の組み合わせで足りる。利用者が自分で出力先を足すのであれば、trait にする。
3. 型を呼び出し元に選ばせるのか、実行時に選ぶのか。前者であればジェネリクスを、後者であれば `dyn` を使う。

一つ目の問いで「いいえ」となれば、まだ抽象化を足す時期ではありません。

ここで出てきた、`enum`とtraitの選び方は、表現問題（expression problem）と呼ばれる、古くからある問題の一例です。`enum`は、種類を追加することには弱いのですが、操作を追加することには強い、という性質があります。反対に、traitは、種類を追加することには強いのですが、操作を追加することには弱い、という性質があります。どちらが正しいということではなく、どちらの変更が起きやすいかによって選びます。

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

今回の配布コードは、テスト用のメモリと、実際の`Write`という二つの実装を持っていて、さらに事後課題では、利用者が出力先を足します。種類が増えていくことが分かっているので、traitを選んでいます。

## 13. 配布コードを読む：logsum に `summary` と `sink` を足す

ここからは、この回の演習の話に移ります。第5回までの`logsum`では、読み込んだ結果の件数を、`main`の中で直接表示していました。今回は、集計の部分を`summary` moduleに、出力の部分を`sink` moduleに分けます。集計の部分は入出力を一切含まず、出力先のほうは、`SummarySink` traitを実装した型が引き受けます。この回の最初に挙げた「処理の本体を入出力から切り離す」という問いへの、一つの答えです。完成例は、[solutions/reference/src/summary.rs](../solutions/reference/src/summary.rs)と[sink.rs](../solutions/reference/src/sink.rs)にあります。そこに出てくる名前と役割を、表にまとめておきます。

![配布コードを読む：logsum に summary と sink を足すの表（列：名前・種類・役割・この回の論点）](figures/tables/table-06.png)

この設計で一つ注目してほしいのは、`Summary`をどんな形式で表示するかが、`Display`の実装一か所にまとまっていることです。`WriterSink`は、`writeln!(self.0, "{summary}")`と書くだけで、形式のことは何も知りません。ですから、表示の形式を変えたいときは、`Display`だけを直せば、標準出力にも、ファイルにも、テスト用の`Vec<u8>`にも、同じ形式が届きます。

`main`では、標準出力のロックを`WriterSink`で包んで、`publish`に渡しています。

```rust
let summary = Summary::from_parsed(&parsed);
// 標準出力のロックを取ってから WriterSink に渡す。ロックは sink と同じ期間だけ保持される。
let mut sink = WriterSink(io::stdout().lock());
publish(&summary, &mut sink).context("結果を書き出せませんでした")?;
```

`publish`が返す`io::Error`には、第5回で学んだ`anyhow`の`context`で文脈が足され、`main`から返されます。一方、出力先が`MemorySink`であれば、失敗の型は`Infallible`なので、`context`を呼ぶ必要もありません。このように、出力先ごとに失敗の型が違っていてもよいのは、8章で見た関連型`Error`のおかげです。

それぞれの関数で、よくある誤りも見ておきます。

`publish`でよくある誤りは、戻り値の型を`io::Result<()>`に固定してしまうことです。そうすると、`MemorySink`のように`io::Error`を返さない出力先が、使えなくなってしまいます。`S::Error`と書いておけば、出力先が選んだ失敗の型が、そのまま呼び出し元まで届きます。

`WriterSink::emit`でよくある誤りは、`let _ = writeln!(...); Ok(())`のように書いて、失敗を捨ててしまうことです。こうすると、ディスクがいっぱいになったときや、パイプの相手が先に終了してしまったときに、出力が欠けたまま、成功として終わってしまいます。事後課題の`sink_errors_reach_caller`が、この誤りを見つけます。

動作例は、次のように実行します。

```sh
cargo run --locked --manifest-path lectures/06-traits-and-generics/examples/demo/Cargo.toml -- shared/data/invalid.log --skip
cargo run --locked --manifest-path lectures/06-traits-and-generics/examples/demo/Cargo.toml --bin static_dyn
```

動作例には、本文の節に対応する実行プログラムが四つ用意してあります。

![配布コードを読む：logsum に summary と sink を足すの表（列：プログラム・対応する節・内容）](figures/tables/table-07.png)

表で参照しているもの：[impl_trait](../examples/demo/src/bin/impl_trait.rs)、[static_dyn](../examples/demo/src/bin/static_dyn.rs)、[std_traits](../examples/demo/src/bin/std_traits.rs)、[newtype](../examples/demo/src/bin/newtype.rs)

## 14. テストは何を確かめているか

演習の目標になるテストも見ておきます。[requirements.rs](../solutions/reference/tests/requirements.rs)の10件は、それぞれ違う誤った実装を見つけるために選んであります。第3〜5回のテストは、`tests/lesson03.rs`から`tests/lesson05.rs`に残してあります。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-08.png)

この中で、`sink_errors_reach_caller`は、少し変わった作りになっています。テストの中で、必ず失敗する出力先`BrokenSink`を定義し、それを`publish`にそのまま渡しているのです。つまり、ライブラリを一行も変更せずに、新しい出力先を足せることを確かめています。traitで境界を切ったことの効果そのものを確かめるテストだと言えます。

もう一つ、`memory_sink_records_publish`の中にある`let Ok(()) = publish(&sample(), &mut sink);`は、`MemorySink`の`Error`が`Infallible`だからこそ、コンパイルできる書き方です。8章で見たとおり、`Infallible`の`Err`は作ることのできない値なので、`Ok(())`だけで、パターンがすべての場合を網羅していることになります。

## 15. 演習・事後課題・設計課題

最後に、この回で取り組む課題をまとめておきます。

授業内の演習の内容は、この回の最後の[演習問題](#演習問題)にあります。`starter`の初期状態では、`cargo check`は成功し、`requirements`のテストは0件成功・6件失敗・4件保留になります。traitと型の定義はすでに配布してあり、`summary.rs`と`sink.rs`の関数とメソッドが`todo!`になっています。

```sh
cd lectures/06-traits-and-generics/exercises/starter
cargo test --locked summary_counts_levels
```

診断の例は五つ用意してあります。各ファイルの先頭のコメントに答えがあるので、予想を書いてから開くようにします。五つのファイルが、それぞれどの規則に関係しているのかは、次の表のとおりです。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-09.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[generic_method_dyn.rs](../examples/diagnostics/generic_method_dyn.rs)、[orphan.rs](../examples/diagnostics/orphan.rs)、[missing_bound.rs](../examples/diagnostics/missing_bound.rs)、[unsatisfied_bound.rs](../examples/diagnostics/unsatisfied_bound.rs)

診断は、次のようにまとめて確かめられます。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、`publish_dyn`を使うテストを通すことと、件数だけを保存する出力先を、利用者の側、つまりテストファイルの中で追加することです。ライブラリを変更せずに追加できたことを、差分で示してもらいます。14章で見た`BrokenSink`と同じことを、自分でやってみる課題です。詳しくは[事後課題](../assignments/homework.md)にあります。

設計課題は、要求の文章だけを渡す演習です。出力の形式（`--format text|kv`）と出力先（`--out FILE`）を選べるようにする、という要求を、`Summary`を変えずに、`SummarySink`の実装を足す形で設計してもらいます。受け入れ条件は、バイナリを外から起動して、その出力と終了コードを確かめるテスト（`exercises/design/acceptance.rs`）として配布します。関数のシグネチャ、型、自分で書くテストは、すべて自分で決めます。手順と評価の観点は、[設計課題の説明](#設計課題)にあります。

## 16. まとめと次回

この回で学んだことを、次の三つにまとめて振り返っておきます。

- trait は必要な操作の約束。境界を書けば、本体はその操作だけで書け、検査は定義の時点で済む。
- ジェネリクスは型ごとに展開される静的ディスパッチ、`dyn` は vtable による動的ディスパッチ。実行時に型を選ぶ必要があるときに `dyn` を使う。
- 失敗の型のように「実装が一つに決める型」は関連型にする。`dyn` にするときは関連型を固定する。

一方で、今回は扱わなかったこともあります。ジェネリックな関連型（GAT）、traitのスーパートレイトとアップキャスト、`async fn`を含むtrait（第10回で触れます）、`Any`による実行時の型の判定などは、発展的な内容なので、この講座では扱いません。

次回は、クロージャとイテレータを学びます。この回の5章で、`impl Iterator<Item = &Record>`という戻り値の型を書きました。実は`Iterator`は、9章の地図にあった標準traitの一つで、`map`や`filter`は、その既定の実装です。また、クロージャそのものも、`Fn`・`FnMut`・`FnOnce`というtraitを実装した値として扱われます。次回は、この回で学んだtraitの知識を土台にして、それらを見ていきます。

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
