# 第3回 講義テキスト：借用・スライス・ライフタイム

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第2回では、`String`を関数に渡すと所有権が移り、呼び出し元ではその値をもう使えなくなる、ということを見ました。そして、長さを数えるだけの関数であっても、所有権を渡してしまうと、呼び出し元が文字列を使い続けるためには戻り値で返してもらう必要がありました。この書き方は正しく動きますが、正直なところ不便です。そこで今回は、「値を所有しないまま、安全に利用するにはどうすればよいか」という問いから出発します。

この問いへの答えが、借用です。借用では、関数に値そのものではなく参照を渡し、所有者は呼び出し元にそのまま残しておきます。そのうえで、Rustのコンパイラは二つのことを検査します。一つは、参照が参照先の値よりも長く生き残らないこと。もう一つは、値を読むための参照と、値を書き換えるための参照とが、同時に使われないことです。この二つの規則さえ理解できれば、今回出てくるエラーのほとんどは読めるようになります。

この本文は、これまでの回と同じく、授業中の参照と授業後の自習を兼ねています。授業はコード例と演習を中心に進むので、途中で迷ったら、該当する節に戻って読み直してください。なお、本文中の図に出てくる矢印や枠は、概念どうしの関係を表したもので、メモリ上で実際にどう配置されているかを描いたものではありません。

授業の時間配分は、次のようになっています。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- 共有参照 `&T` と可変参照 `&mut T` を使い分け、借用の競合を説明できる。
- 借用がどこで終わるかを、最後の使用箇所から読める。
- 読むだけの関数を `&str` や `&[T]` で受け取るように設計できる。
- ライフタイム注釈が「参照同士の関係」を表すもので、寿命を延ばさないことを説明できる。

## 1. 所有権を渡さずに使いたい

まずは、第2回の書き方を振り返るところから始めます。長さを数えるだけの関数に`String`を渡すと、所有権が移ってしまうのでした。

<!-- standalone -->
```rust
// 第2回の書き方：所有権を受け取り、使い終わったら返す
fn measure(text: String) -> (String, usize) {
    let size = text.len();
    (text, size) // 呼び出し元がまた使えるように、所有権を返す
}

fn main() {
    let line = String::from("INFO|起動");
    let (line, size) = measure(line); // 返してもらった値を同じ名前で受け直す
    assert_eq!(size, 11);
    println!("{line}");
}
```

このコードはちゃんと動きます。けれども、値を読むだけの関数を呼ぶたびに、毎回このように所有権を渡しては返してもらう、という受け渡しを書くのは煩雑です。そこで、参照を使って書き直すと、次のようになります。

<!-- standalone -->
```rust
// 参照を受け取る：所有権は呼び出し元に残る
fn measure(text: &str) -> usize {
    text.len()
}

fn main() {
    let line = String::from("INFO|起動");
    let size = measure(&line); // &line は line への共有参照
    assert_eq!(size, 11);
    println!("{line}"); // line の所有者は最初から最後まで main
}
```

関数の呼び出しが終わった後でも`line`を使えるのは、所有権が関数から「戻ってきた」からではありません。そもそも最初から、所有権は移っていないのです。よくある誤解は、借用を「一時的に所有権を貸して、後で返してもらうこと」だと捉えてしまうことです。実際には、所有者は一度も変わっていません。関数が受け取っているのは、値そのものではなく、参照という別の値です。

Python・Ruby・Javaの経験がある人にとっては、オブジェクトを引数に渡すと参照が共有される、という振る舞いは見慣れたものでしょう。この点だけを見れば、Rustの`&`は、決して目新しい仕組みではありません。違うのは、その参照について、「いつまで使えるのか」と「誰が書き換えられるのか」を、コンパイラがずっと追跡している点です。この追跡の仕組みを理解することが、今回の中心になります。

借用の関係を図にすると、次のようになります。

![借用：所有者は移さず、参照を渡す。呼び出し元：Stringを所有し続ける。共有参照 &str：読む処理へ一時的に渡す。戻り値の参照：元の文字列が有効な範囲で使う](figures/borrow-owner.png)

図1：借用では所有者は移らない。関数へ渡るのは参照で、戻り値が参照なら、元の文字列が有効な間だけ使える。

## 2. 借用の規則は一文で言える

1章で、コンパイラは参照について二つのことを追跡している、と書きました。その追跡の基準になっている借用の規則は、実は次の一文にまとめることができます。

> ある値について、同時に使える参照は「`&mut` が一つ」か「`&` が何個でも」のどちらかである。そして、どの参照も参照先より長くは生きられない。

前半が「誰が書き換えられるか」についての規則で、後半が「いつまで使えるか」についての規則です。前半の規則を図にすると、次のようになります。

![同じ値に対して、共有参照なら同時にいくつでも持てるが、その間は変更できない。可変参照は一つだけで、その間はほかの参照を持てない。両方を同時に持つとE0502、可変参照を二つ持つとE0499になる。](figures/shared-or-exclusive.png)

図2：共有参照はいくつでも、可変参照は一つだけ。二つを同時に持つ組み合わせが拒否される。

同じ値に対して、どんな組み合わせの参照なら同時に使えるのかを、表にまとめておきます。

![借用の規則は一文で言えるの表（列：同時に使おうとする組み合わせ・許されるか・理由）](figures/tables/table-02.png)

表の一行目にあるとおり、共有参照どうしであれば、同時にいくつ作っても構いません。どれも読むだけなので、互いの前提を壊すことがないからです。

<!-- standalone -->
```rust
fn main() {
    let record = String::from("WARN|再試行");
    let a = &record;
    let b = &record; // 共有参照は同時にいくつあってもよい
    assert_eq!(a, b);
    println!("{a} / {b} / {record}"); // 所有者からも読める
}
```

では、なぜこのような規則があるのでしょうか。その目的は、Javaの`ConcurrentModificationException`や、Pythonでリストを反復しながら要素を削除したときに起きる不思議な結果のような問題を、プログラムを実行する前に防ぐことにあります。この点は、第5節で三つの言語を並べて確かめます。

一つ注意しておくと、`&T`を「参照の先の中身は絶対に変わらない」という意味にまで広げて考えすぎないようにしてください。`Cell`や`Mutex`のように内部可変性を持つ型では、共有参照からでも中身を変更できます。ただし、それは、その型が別の仕組みで安全を保証しているからできることです。今回扱う`String`や`Vec`では、中身を変更するには必ず`&mut`が必要になります。

## 3. 借用は最後の使用で終わる

2章の規則では、「同時に使える参照」という言い方をしました。では、ある参照を使っている期間、つまり借用の期間は、いつ始まっていつ終わるのでしょうか。これが分からないと、規則に違反しているかどうかを判断できません。

借用がいつ終わるのかは、中括弧の位置ではなく、その参照が最後に使われた場所で決まります。この仕組みを、非字句的ライフタイム（Non-Lexical Lifetimes、NLL）と呼びます。

<!-- standalone -->
```rust
fn main() {
    let mut text = String::from("INFO");
    let view = &text;
    println!("before={view}"); // view の最後の使用。共有借用はここで終わる
    text.push_str(" [checked]"); // もう競合しないので、変更できる
    println!("after={text}");
}
```

このコードで、`view`という名前自体は、ブロックの終わりまでずっと見えています。しかし、`println!`の行より後では`view`を使っていないので、借用はその`println!`の行で終わっています。そのため、次の行で`text`を変更しても、共有借用と競合しません。名前がまだ見えていることと、借用がまだ必要であることとは、別の話なのです。

では、最後の`println!`を、`text`ではなく`view`を表示するように変えるとどうなるでしょうか。今度はコンパイルできなくなります。配布している[examples/diagnostics/rejected.rs](../examples/diagnostics/rejected.rs)が、その例です。

```rust,compile_fail,E0502
fn main() {
    let mut s = String::from("INFO");
    let view = &s; // 共有借用の開始
    s.push_str("!"); // ここで可変借用が必要になる。view はまだ後で使われる
    println!("{view}"); // view の最後の使用。借用はここまで続いている
}
```

このときの診断は`error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable`です。この診断には、三つの場所が示されます。共有借用を作った行、可変借用が必要になった行、そして共有借用を後で使っている行です。直し方を考えるときに手がかりになるのは、三つ目の行です。この行があるせいで借用の期間が延びているのですから、表示を変更より前に移すか、変更した後の値を改めて借りて表示するか、どちらかを意図に合わせて選びます。

借用の期間と変更との関係を、図で確かめておきましょう。

![最後の使用箇所と変更箇所を比べる。共有参照を作る：let view = &record。変更しようとする：viewを後で使うなら競合する。viewを最後に使う：この順序がE0502の手掛かり](figures/borrow-period.png)

図3：借用の期間は、作った場所から最後に使う場所まで。変更がその間に入ると E0502 になる。

最後に、ここでよくある誤解にも触れておきます。それは、借用が終わると値も一緒に破棄される、と考えてしまうことです。参照の期間が終わっても、所有者の`text`は、関数の終わりまで生きています。借用の期間と、所有している値が破棄される時点とは、それぞれ別々に決まるのです。第2回の3.2で、名前の寿命と値を使える期間を分けて考えたのと同じことです。

## 4. 可変参照は同時に一つ

ここまでは、主に共有参照を見てきました。この章では、2章の規則のもう一方、可変参照`&mut T`を見ていきます。

`&mut T`を受け取る関数は、その参照を通じて値を変更できます。呼び出す側では、変数を`let mut`で宣言しておき、渡すときに`&mut`を付けます。

<!-- standalone -->
```rust
fn mark(record: &mut String) {
    record.push_str(" [checked]"); // 呼び出し元の String をその場で変更する
}

fn main() {
    let mut record = String::from("ERROR|停止");
    mark(&mut record); // 所有権は渡さない。可変参照だけを渡す
    mark(&mut record); // 前の可変借用は終わっているので、もう一度渡せる
    assert_eq!(record, "ERROR|停止 [checked] [checked]");
}
```

このコードでは、`mark`を二回呼び出していて、そのたびに`&mut record`という可変参照を作っています。可変参照を二回作ること自体は、まったく問題ありません。一回目の呼び出しが終わった時点で、一回目の可変借用は終わっているからです。問題になるのは、二つの可変参照が使われる期間が重なってしまうときです。次の例も、期間が重なっていないので問題なく動きます。

<!-- standalone -->
```rust
fn main() {
    let mut text = String::from("a");
    let first = &mut text;
    first.push('b'); // first の最後の使用
    let second = &mut text; // first はもう使わないので作れる
    second.push('c');
    assert_eq!(text, "abc");
}
```

ところが、`first`を、`second`を作った後でも使おうとすると、二つの期間が重なってしまいます。これが、[two_mutable.rs](../examples/diagnostics/two_mutable.rs)のE0499です。

```rust,compile_fail,E0499
fn main() {
    let mut text = String::from("a");
    let first = &mut text;
    let second = &mut text; // first がまだ後で使われるので、二つ目は作れない
    second.push('c');
    first.push('b');
    println!("{text}");
}
```

ここでよくある誤解は、「可変参照は、プログラム全体で一つしか作れない」と覚えてしまうことです。制約がかかるのは、同じ値に対して、同じ期間に使う場合だけです。別々の値であれば、それぞれへの可変参照を同時に持っていても構いません。

もう一つ、慣れるまでは不思議に見える例があります。`&mut`を関数に渡した後でも、同じ可変参照を、また使い続けられるのです。

<!-- standalone -->
```rust
fn add_tag(record: &mut String, tag: &str) {
    record.push(' ');
    record.push_str(tag);
}

fn main() {
    let mut record = String::from("INFO|起動");
    let handle = &mut record;
    add_tag(handle, "[checked]"); // ここでは &mut *handle という一時的な借用が渡る
    add_tag(handle, "[sent]"); // handle 自体はムーブされていないので、また使える
    assert_eq!(record, "INFO|起動 [checked] [sent]");
}
```

第2回で学んだことを思い出すと、これは少しおかしく見えるはずです。`&mut String`は`Copy`ではないので、本来なら、関数に一度渡した時点でムーブされてしまうはずだからです。種明かしをすると、可変参照を関数の引数として渡すとき、コンパイラは`&mut *handle`という短い借用を作り直して渡しています。これを再借用と呼びます。関数の呼び出しが終わると、この再借用も終わるので、`handle`そのものはムーブされずに残り、続けて使えるのです。

## 5. コレクションへの参照を持ったまま変更しない

ここまでで、借用の規則と、借用の期間の決まり方を見てきました。では、こうした規則は、実際のコードでどんなときに一番効いてくるのでしょうか。代表的なのが、コレクションの要素への参照を持ったまま、そのコレクションを変更しようとする場面です。たとえば、先頭の要素への参照を覚えておき、列に要素を追加してから、覚えておいた先頭の要素を表示する、というコードを考えます。PythonやJavaであれば、何の問題もなく書けるコードです。

ところがRustでは、これはコンパイルできません。その理由を、まず図で見ておきます。

![Vecの要素への参照firstを持ったままpushすると、容量が足りない場合に要素は新しい領域へ移り、古い領域は解放される。firstは解放された領域を指すことになるため、コンパイラはpushをE0502で拒否する。](figures/vec-reallocation.png)

図4：`push` は要素を別の領域へ移すことがある。古い領域を指す参照が残らないよう、借用中の変更は拒否される。

実際のコードは次のとおりです。

```rust,compile_fail,E0502
fn main() {
    let mut levels = vec![String::from("INFO"), String::from("WARN")];
    let first = &levels[0]; // 要素への共有借用
    levels.push(String::from("ERROR")); // push は再確保で要素を移動させ得るので、可変借用が要る
    println!("first={first}"); // first はまだ使われている
}
```

[push_while_borrowed.rs](../examples/diagnostics/push_while_borrowed.rs)は、E0502で拒否されます。図にあったように、`Vec`は容量が足りなくなると、より大きな領域を確保し直して、要素をそちらへ移します。すると、移る前の古い場所を指したままの参照は、すでに解放されたメモリを指すことになってしまいます。Rustは、`push`が`&mut self`を要求する、という型の規則だけで、この問題を防いでいるのです。共有借用の`first`がまだ使われているので、`push`に必要な可変借用を作れない、というわけです。

実は、同じ種類の問題は、ほかの言語でも起こります。ただし、問題が見つかるのは実行したときで、しかも必ず見つかるとは限りません。たとえばPythonでは、リストを反復しながら要素を削除すると、例外は出ないのに、一部の要素が削除されずに残ってしまいます。

<!-- compare -->
```python
levels = ["INFO", "DEBUG", "DEBUG", "WARN"]
for level in levels:
    if level == "DEBUG":
        levels.remove(level)  # 反復中のリストを変更している
print(levels)  # ['INFO', 'DEBUG', 'WARN']：二つ目の DEBUG が残る
assert levels == ["INFO", "DEBUG", "WARN"]
```

Javaの`ArrayList`は、反復している最中に変更されたことを検出すると、`ConcurrentModificationException`を送出します。ただし、これも検出されるのは実行時で、要素の数や位置によっては、検出されないまま終わってしまうこともあります。

<!-- compare -->
```java
import java.util.*;

class Main {
    public static void main(String[] args) {
        List<String> levels = new ArrayList<>(List.of("INFO", "DEBUG", "WARN", "ERROR"));
        try {
            for (String level : levels) {
                if (level.equals("DEBUG")) levels.remove(level); // 反復中に変更
            }
        } catch (ConcurrentModificationException e) {
            System.out.println("実行時に検出: " + e.getClass().getSimpleName());
        }
    }
}
```

Rustで同じことをしようとすると、反復が`levels`を借用している間に、`levels.remove`が`&mut`を要求することになるので、コンパイルが通りません。Rustでこうした処理を書くときは、「条件に合うものだけを残す」と宣言する`retain`を使います。

<!-- standalone -->
```rust
fn main() {
    let mut levels = vec!["INFO", "DEBUG", "DEBUG", "WARN"];
    levels.retain(|level| *level != "DEBUG"); // 反復と削除を Vec 自身が一度に行う
    assert_eq!(levels, ["INFO", "WARN"]);
}
```

それでは、参照を持ったまま変更したくなったときは、一般にどうすればよいのでしょうか。検討する順番を決めておくと便利です。次の三つを、上から順に検討します。

1. 順序を入れ替える。参照を使い終えてから変更する。
2. 参照の代わりに位置（インデックス）を覚える。変更後に改めて読む。
3. 必要な値だけを複製する。`let first = levels[0].clone();` のように、所有する値として持つ。

一つ目で済むなら、それが一番簡単です。二つ目、三つ目と進むほど、記憶や複製の手間が増えていきます。

`clone`は、最後の手段というわけではありません。しかし、最初に手を伸ばす手段でもありません。第2回の8.4で考えたとおり、複製するのは、元の値とは独立して持ち続ける必要があるときです。

## 6. `String` と `&str`、`Vec<T>` と `&[T]`

ここからは、借用を使った関数を設計するときに、引数の型として何を選べばよいのかを考えます。第2回では`String`と`&str`の違いを簡単に見ましたが、ここで改めて整理しておきます。

`String`は文字列のデータを所有する型で、`&str`は、どこかにある文字列の一部分を指す参照です。`&str`は、「どこから始まるか」と「何バイトあるか」という二つの情報を持っていて、文字列リテラルでも、`String`の全体でも、その一部分でも、同じように指すことができます。

この性質があるので、値を読むだけの関数は、`&String`ではなく`&str`で受け取るようにすると、呼び出す側の選択肢が広がります。

<!-- standalone -->
```rust
// &str で受け取ると、String・リテラル・部分文字列のどれでも渡せる
fn count_bars(text: &str) -> usize {
    text.matches('|').count()
}

fn main() {
    let owned = String::from("INFO|a|b");
    assert_eq!(count_bars(&owned), 2); // &String は自動で &str に変換される
    assert_eq!(count_bars("WARN|c"), 1); // リテラルはもともと &str
    assert_eq!(count_bars(&owned[5..]), 1); // 一部だけを借りる。複製はしない
}
```

一つ目の呼び出しで、`&String`をそのまま`&str`を受け取る関数に渡せているのは、参照外し型強制（deref coercion）という自動的な変換のおかげです。そして、まったく同じ関係が、`Vec<T>`と`&[T]`の間にもあります。

<!-- standalone -->
```rust
// &[i32] で受け取ると、配列・Vec・その一部のどれでも渡せる
fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn main() {
    let array = [1, 2, 3];
    let vector = vec![10, 20, 30, 40];
    assert_eq!(total(&array), 6);
    assert_eq!(total(&vector), 100);
    assert_eq!(total(&vector[1..3]), 50); // 20 と 30 だけを借りる
}
```

所有する型と、借りて読む型、借りて変更する型の対応を、表にまとめておきます。

![String と &str、Vec<T> と &Tの表（列：所有する型・借りて読む型・借りて変更する型）](figures/tables/table-03.png)

表の右の列のとおり、値を変更する場合には、どんな変更をするのかによって型を選びます。たとえば、文字列の末尾に追加すると長さが変わるので、`&mut str`では足りず、`&mut String`が必要です。一方、並べ替えのように要素の数を変えない変更であれば、`&mut [T]`で十分です。

ここで、ほかの言語の部分文字列と比べておきます。Pythonの`line[:4]`は、新しい文字列を作ります。

<!-- compare -->
```python
line = "INFO|起動"
level = line[:4]  # 新しい str が作られる（元の文字列とは別の値）
assert level == "INFO"
assert len(line) == 7  # Python の len は文字数
assert len(line.encode("utf-8")) == 11  # UTF-8 のバイト数は別に数える
print(level)
```

Rubyの`line[0, 4]`も、同じように新しい`String`を返します。そのうえで、元の文字列は`<<`によって、その場で書き換えることができます。

<!-- compare -->
```ruby
line = +"INFO|起動"   # + で変更可能な文字列にする
level = line[0, 4]     # 新しい String が作られる
line << " [checked]"   # 元の文字列をその場で変更できる
raise unless level == "INFO"
raise unless line.bytesize == 21
puts level, line
```

Javaの`substring`も、現在の実装では新しい文字列を作ります。これに対して、Rustの`&line[..4]`は、複製をせず、元の`String`の一部を指すだけです。その代わり、元の`String`が生きている間しか使えません。複製しないという利点と、寿命の制約とが、ちょうどセットになっているわけです。

ここまでの関係を、6章の最初の例の文字列で図にすると、次のようになります。

![ownedのヒープ上の領域にINFO|a|bの8バイトがある。&ownedは位置0・長さ8で全体を、範囲5..で切り出した&strは位置5・長さ3で一部を、複製せずに借りて指す。PythonやRubyの部分文字列は新しい文字列を作る。Rustの&strは元のStringが生きている間しか使えない。](figures/str-view.png)

図5：`&str` は位置と長さで元の文字列の一部を指す。複製しない代わりに、元の値より長くは使えない。

## 7. UTF-8 ではバイト境界を自分で選ばない

6章で、`&line[..4]`のように範囲を指定して文字列の一部を借りられることを見ました。ただし、この範囲の指定には、日本語のような文字を扱うときに気をつけなければならない点があります。

第2回の6.5でも触れたとおり、`String`や`&str`の`len`は、文字数ではなくバイト数を返します。日本語の多くの文字はUTF-8で3バイトなので、`"記録".len()`は6になります。

<!-- standalone -->
```rust
fn main() {
    let text = "記録";
    assert_eq!(text.len(), 6); // バイト数
    assert_eq!(text.chars().count(), 2); // 文字（Unicode スカラー値）の数
    assert_eq!(text.get(..1), None); // 1バイト目は文字の途中なので None
    assert_eq!(text.get(..3), Some("記")); // 3バイトなら文字の境界
    let positions: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    assert_eq!(positions, [0, 3]); // 各文字が始まるバイト位置
}
```

問題になるのは、`&text[..1]`のように、添字を使って直接切り出す場合です。指定した位置が文字の途中だと、プログラムはパニックで止まってしまいます。コンパイラの借用検査は、その範囲が文字の境界にあるかどうかまでは調べてくれません。ですから、境界がどこにあるか分からない位置で切りたいときは、失敗を`None`として受け取れる`get`を使うか、`char_indices`で文字の境界を求めてから切るようにします。

「記録」の6バイトと、切り出す位置との関係を図にすると、次のようになります。

![記録という文字列はUTF-8で6バイト。0から2バイト目が記、3から5バイト目が録で、文字の境界は0、3、6。get(..3)はSome(記)、get(..1)はNoneを返す。先頭1バイトを添字の範囲で切り出すと、文字の途中なので実行時にパニックになる。](figures/utf8-boundaries.png)

図6：範囲で切り出す位置は文字の境界でなければならない。境界が分からない位置では `get` を使う。

ここでよくある誤解は、「日本語は3バイトだから、3バイトずつ進めばよい」と考えることです。実際には、絵文字は4バイト、半角の英数字は1バイトですし、結合文字のように、人が一文字だと感じるものが、複数の`char`からできている場合もあります。幸い、今回の`split_line`では、区切り文字の`|`を`split_once`で探すので、文字の境界を自分で計算するコードを書く必要はありません。

## 8. 入力の一部を返す関数と、省略規則

ここまでは、参照を引数として受け取る関数を見てきました。この章からは、参照を戻り値として返す関数を考えます。戻り値が参照になると、「その参照はいつまで使えるのか」を、関数の型の上で表す必要が出てきます。それを表すのが、ライフタイムです。

入力の一部への参照を返す関数から始めましょう。次の`split_pair`は、一行のログを最初の`|`で左右に分け、二つの`&str`を返します。配布コードの`split_line`は、これを第10節で見る構造体`LineView`に包んだものです。

```rust
/// 一行のログ `LEVEL|message` を、最初の `|` で左右に分ける。
fn split_pair(line: &str) -> Option<(&str, &str)> {
    // split_once は区切りの位置で切るので、UTF-8 の文字境界を壊さない。
    let (level, message) = line.split_once('|')?;
    if level.is_empty() || message.is_empty() {
        return None;
    }
    Some((level, message))
}
```

この関数の戻り値の`&str`には、寿命を表す注釈が付いていません。それでもコンパイルできるのは、注釈を省略しても、コンパイラが三つの規則によって、引数と戻り値の関係を推論してくれるからです。その三つの規則を、`split_pair`に当てはめてみると、次のようになります。

![入力の一部を返す関数と、省略規則の表（列：規則・内容・split_pair への当てはめ）](figures/tables/table-04.png)

`split_pair`は参照の引数が`line`の一つだけなので、規則2が当てはまります。その結果、省略せずに書くと、`fn split_pair<'a>(line: &'a str) -> Option<(&'a str, &'a str)>`という型になります。これは、「戻り値は、`line`が有効な間だけ使える」という意味です。呼び出す側は、この約束に従って戻り値を使うことになります。

この関数を、実際に呼び出して使ってみます。

<!-- standalone -->
```rust
fn split_pair(line: &str) -> Option<(&str, &str)> {
    let (level, message) = line.split_once('|')?;
    if level.is_empty() || message.is_empty() {
        return None;
    }
    Some((level, message))
}

fn main() {
    let line = String::from("INFO|a|b");
    let (level, message) = split_pair(&line).expect("区切りがある");
    assert_eq!(level, "INFO");
    assert_eq!(message, "a|b"); // 二つ目以降の | はメッセージの一部として残る
    assert_eq!(split_pair("INFO"), None);
    assert_eq!(split_pair("|x"), None);
}
```

このコードの中の`?`は、`Option`に対しても使えます。`split_once`が`None`を返したら、`split_pair`もその場で`None`を返して終わります。第5回では、同じ`?`を`Result`に対して使い、「なぜ読めなかったのか」という理由も一緒に返すようにします。

## 9. 寿命注釈は関係を書く。寿命を延ばすものではない

8章の`split_pair`は、参照の引数が一つだったので、注釈を省略できました。では、参照の引数が二つある場合はどうでしょうか。この場合、規則2は使えないので、戻り値がどちらの引数と関係しているのかを、自分で注釈として書く必要があります。次の`longer`は、二つの入力のうち、バイト数が長いほうを返す関数です。

<!-- standalone -->
```rust
// 戻り値が left と right のどちらから来るかは実行時に決まる。
// そこで両方に同じ 'a を付け、「戻り値は両方が有効な間だけ使える」と約束する。
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() { left } else { right }
}

fn main() {
    let left = String::from("long");
    let right = String::from("x");
    let result = longer(&left, &right);
    assert_eq!(result, "long"); // left と right がまだ有効なので使える
}
```

ここで、`'a`という注釈の意味を正しく捉えておくことが大切です。`'a`は、「何秒生きる」というような長さを表しているのではありません。関数が呼び出されるたびに、コンパイラが「`left`も`right`も両方とも有効な範囲」を探して、それを`'a`として選ぶのです。ですから、片方の値を先に破棄すると、その範囲は狭くなります。

```rust,compile_fail,E0597
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() { left } else { right }
}

fn main() {
    let left = String::from("long");
    let result;
    {
        let right = String::from("x");
        result = longer(&left, &right); // 戻り値は right が有効な間しか使えない
    } // right はここで破棄される
    println!("{result}");
}
```

[outlive.rs](../examples/diagnostics/outlive.rs)は、E0597で拒否されます。このコードでは、実際に返されるのは`left`のほうなので、実行してみれば何の問題も起きないように見えます。しかし、コンパイラは、実行したときにどの値になるかではなく、関数の型に書かれた約束をもとに判断します。`longer`の型は「どちらを返すかは分からない」と宣言しているので、戻り値は`right`の寿命にも縛られるのです。

反対に、注釈を片方の引数にだけ付けて、`fn longer<'a>(left: &'a str, right: &str) -> &'a str`と書いたとしたらどうでしょうか。この場合は、関数の定義そのものがE0621（explicit lifetime required in the type of `right`）で拒否されます。関数の中に`right`を返す分岐があるのに、`right`と戻り値との関係が、型に書かれていないからです。このときの診断の`help:`は、`right`にも`'a`を付ける修正を提案してくれます。

もう一つ大事なのは、注釈をどう書いても、関数の中で作った値への参照を返すことはできない、ということです。

```rust,compile_fail,E0515
fn make_label<'a>(level: &'a str) -> &'a str {
    let owned = format!("[{level}]"); // owned はこの関数の終わりで破棄される
    &owned
}

fn main() {
    println!("{}", make_label("INFO"));
}
```

[return_local.rs](../examples/diagnostics/return_local.rs)のE0515は、注釈を正しく書いても消えません。関数の中で作った`owned`は関数の終わりで破棄されるので、それへの参照を返すことは、どうやっても「参照は参照先より長く生きられない」という規則に反するからです。この場合の正しい直し方は、参照ではなく、所有する値である`String`を返すことです。

<!-- standalone -->
```rust
fn make_label(level: &str) -> String {
    format!("[{level}]") // 新しく作った値は、所有権ごと呼び出し元へ渡す
}

fn main() {
    assert_eq!(make_label("INFO"), "[INFO]");
}
```

ここまでの`longer`の約束を、図にまとめると次のようになります。

![戻り値は参照元より長く使えない。left と right：両方が有効な範囲を確認する。longerで選ぶ：参照を返す。新しい所有値は作らない。返された参照：共通の利用可能範囲で使用する](figures/lifetime-contract.png)

図7：`longer` の戻り値は、`left` と `right` の両方が有効な範囲でだけ使える。

この章の最後に、寿命のエラーについてよくある誤解に触れておきます。それは、エラーが出たら`'static`を付ければ解決する、と考えることです。`'static`は「プログラムが終わるまで有効」という約束なので、関数の中で作った`String`への参照に付けることはできません。寿命のエラーが出たときは、注釈の書き方を工夫するのではなく、データを誰が持つのかという設計を見直す合図だと受け止めてください。

## 10. 参照を持つ構造体

ここまでは、関数の引数や戻り値としての参照を見てきました。参照は、構造体のフィールドに持たせることもできます。その場合には、構造体にも寿命のパラメータを付けます。次の例は、ログ全体を一つの`String`として読み込み、各行を複製せずに分解するものです。配布コードの`LineView`と同じ形をしています。

<!-- standalone -->
```rust
// 入力テキストの一部を借りて保持する。'a は「この値は入力より長く生きられない」という印
#[derive(Debug, Clone, Copy)]
struct LineView<'a> {
    level: &'a str,
    message: &'a str,
}

// 戻り値の各要素は text の一部を指す。'_ は「省略規則に任せる」という意味
fn parse_views(text: &str) -> Vec<LineView<'_>> {
    text.lines()
        .filter_map(|line| line.split_once('|'))
        .map(|(level, message)| LineView { level, message })
        .collect()
}

fn main() {
    let text = String::from("INFO|起動\nWARN|再試行\nERROR|停止");
    let views = parse_views(&text); // 文字列の複製は 0 回
    assert_eq!(views.len(), 3);
    assert_eq!(views[1].level, "WARN");
    assert_eq!(views[2].message, "停止");

    // ERROR の内容だけを、text より長く持ち続けたい。ここで初めて複製する
    let kept: Vec<String> = views
        .iter()
        .filter(|v| v.level == "ERROR")
        .map(|v| v.message.to_owned())
        .collect();
    drop(views);
    drop(text); // 元のテキストを捨てても kept は使える
    assert_eq!(kept, ["停止"]);
}
```

この例では、`parse_views`で各行を分解する間、文字列の複製は一度も起きていません。`LineView`の`level`と`message`は、どちらも元の`text`の一部を指しているだけだからです。その代わり、`views`は`text`より長く生きることはできません。後半で、`ERROR`の行の内容だけを`text`より長く持ち続けたくなったところで、初めて`to_owned()`で複製しています。だからこそ、その後で`views`と`text`を破棄しても、`kept`は使い続けられるのです。

`text`、`views`、`kept`の関係を図にすると、次のようになります。

![textというStringが3行の入力を所有し、viewsの各要素のLineViewは、levelとmessageでtextの一部を指す。viewsはtextより長く使えない。ERRORの行のメッセージだけをto_ownedで複製したkeptは、textを破棄した後も使える。](figures/line-view-borrow.png)

図8：参照を持つ構造体は複製せずに読む。元より長く持ち続けたい分だけ、所有する値に複製する。

このように、参照を持つ構造体と、値を所有する構造体とでは、性質が違います。その違いを表にまとめておきます。

![参照を持つ構造体の表（列：観点・LineView<'a>（参照を持つ）・Record { message: String, .. }（所有する））](figures/tables/table-05.png)

第4回で作る`Record`は、値を所有する形の構造体です。ファイルから読み込んだ内容を、読み込みの処理の外へ返して、その後も使い続けるからです。どちらの形が正しいということではなく、データをどこまで持ち運ぶのかによって選びます。

ところで、参照を持つ構造体を引数に取る関数では、「どの寿命の参照を返すのか」を、もう一段細かく書き分けることができます。配布コードの`longest_message`は、`LineView`のスライスから、一番長いメッセージを返す関数です。

<!-- standalone -->
```rust
#[derive(Debug, Clone, Copy)]
struct LineView<'a> {
    level: &'a str,
    message: &'a str,
}

// 戻り値の 'a は「views というスライス」ではなく「各 LineView が指す本文」の寿命。
// views を捨てたあとも、本文が生きていれば結果を使える。
fn longest_message<'a>(views: &[LineView<'a>]) -> Option<&'a str> {
    let mut best: Option<&'a str> = None;
    for view in views {
        match best {
            Some(current) if current.len() >= view.message.len() => {}
            _ => best = Some(view.message),
        }
    }
    best
}

fn main() {
    let text = String::from("INFO|短い\nWARN|もっと長いメッセージ");
    let found = {
        let views: Vec<LineView<'_>> = text
            .lines()
            .filter_map(|line| line.split_once('|'))
            .map(|(level, message)| LineView { level, message })
            .collect();
        assert_eq!(views[0].level, "INFO");
        longest_message(&views)
    }; // views はここで破棄される
    assert_eq!(found, Some("もっと長いメッセージ"));
}
```

この関数の引数`views: &[LineView<'a>]`には、実は寿命が二つ含まれています。一つは、スライスそのものを借りている期間で、これは省略されていて名前が付いていません。もう一つは、スライスの要素の`LineView`が指している本文の期間で、こちらが`'a`です。戻り値に`'a`を付けたので、結果はこの本文の期間にだけ結び付き、スライスを借りている短いほうの期間には縛られません。だから、`main`の中でブロックを抜けて`views`が破棄された後でも、`found`を使えるのです。

もし、注釈を省略して`fn longest_message(views: &[LineView]) -> Option<&str>`と書いたらどうなるでしょうか。その場合は、8章の省略規則2によって、戻り値はスライスの借用のほうに結び付けられてしまいます。そうすると、上の`main`では、ブロックの外で`found`を使えなくなります。ここでよくある誤解は、寿命注釈は、省略できるのであればいつでも省略したほうがよい、と思い込むことです。省略規則が選ぶ関係と、関数が実際に保証したい関係とが違うときには、注釈を書いて、その関係をはっきり書き分けます。

この例を実行できる形にしたものは、[record_view.rs](../examples/demo/src/bin/record_view.rs)にあります。

## 11. 借用したまま、別スレッドへ渡せるか

この回の内容の最後に、第9回へつながる問いを一つ置いておきます。借りている文字列の長さを、別のスレッドで数えたいとしましょう。

```rust,compile_fail,E0373
use std::thread;

fn main() {
    let line = String::from("INFO|起動");
    let handle = thread::spawn(|| line.len()); // spawn したスレッドは main より長く動き得る
    println!("{}", handle.join().unwrap());
}
```

[thread_borrow.rs](../examples/diagnostics/thread_borrow.rs)は、E0373で拒否されます。`thread::spawn`で起動したスレッドは、それを起動した関数よりも長く動き続けるかもしれません。もしそうなったら、`line`への参照が、すでに破棄された後の値を指してしまうことになります。コンパイラは、その可能性を拒否しているのです。

もっとも、このコードは、`join`でスレッドの終了を待っているので、実際には安全です。その「必ず終了を待つ」ということをコンパイラに伝える方法が`std::thread::scope`で、これは第9回で扱います。ここでは、今回の規則「参照は参照先より長く生きられない」が、スレッドの場面でもそのまま使われている、ということを覚えておいてください。

## 12. この講座で育てるCLI：logsum

ここからは、この回の演習の話に移ります。その前に、第3回から始まる演習全体の流れを説明しておきます。

第3回から第10回までの演習では、`logsum`という一つのコマンドラインツールを、回を追うごとに少しずつ育てていきます。入力は`LEVEL|message`という形式のUTF-8のログです。最終的には、複数のファイルを並行して読み、レベルごとの件数と、よく出てくるメッセージを出力するCLIになります。そして第11〜13回では、このCLIに機能を追加する作業をAIと協働して行い、第13回でその成果を発表します。

各回でどんなmoduleを足し、どんな機能が増えていくのかを、表にまとめておきます。

![この講座で育てるCLI：logsumの表（列：回・足すmodule・足す機能）](figures/tables/table-06.png)

今回の第3回で足すのは、表の一行目の`line`です。一行を借用したまま切り分ける、という、まさにこの回で学んだ内容を使うmoduleです。

各回の`starter`は、前回の完成例に、その回で書く関数を`todo!`として加えたものです。前回の自分の解答から始めても構いません。その場合は、その回の`src`にあるmoduleと`tests/requirements.rs`を、自分のpackageにコピーしてください。配布する`starter`は、前回の課題が終わっていなくても、今回の内容に取り組めるようにするために用意しています。

今回の完成例は、[solutions/reference/src/line.rs](../solutions/reference/src/line.rs)にあります。そこに含まれる四つの関数の役割は、次のとおりです。

![この講座で育てるCLI：logsumの表（列：関数・受け取るもの・返すもの・この関数で確かめること）](figures/tables/table-07.png)

それぞれの関数で、よくある誤りを見ておきます。

`split_line`でよくある誤りは、`LineView`のフィールドを`String`にして、`to_owned()`で複製してしまうことです。こうしても、テストの多くは通ってしまいます。しかし、呼び出すたびに二回の複製が起きるうえに、型を見ても「入力の一部を返す」という意味が読み取れなくなります。テスト`split_borrows_from_input`は、返された`&str`が入力の範囲の中を指しているかどうかをポインタで確かめることで、この誤りを見つけます。

`normalize_level`でよくある誤りは、引数を`level: String`にして、新しい`String`を返す形にすることです。これは第2回で学んだ書き方なので、間違いというわけではありません。ただ、今回の約束は「呼び出し元が持ち続ける値を、その場で変更する」ことです。なお、6章の表で見たとおり、`&mut str`を受け取る形にすると、大文字にしたときに長さが変わる場合を扱えません。そのため、`&mut String`を受け取ります。

`longest_message`でよくある誤りは、寿命注釈を省略してしまうことです。第10節で見たとおり、省略すると戻り値がスライスの借用に結び付いてしまい、事後課題のテスト`longest_outlives_views`がコンパイルできなくなります。

実行の入口である[main.rs](../solutions/reference/src/main.rs)は、固定の本文を`content_lines`と`split_line`で切り分け、レベルを`normalize_level`でそろえてから表示します。このとき、`LineView`のレベルは借用なので、書き換える前に`to_string()`で所有する`String`を作っています。借用しているものは書き換えられないので、書き換えたいときは自分の値を持つ必要がある、という、この回の内容がここでも表れています。

動作例は、次のように実行します。

```sh
cargo run --locked --manifest-path lectures/03-borrowing-and-lifetimes/examples/demo/Cargo.toml
cargo run --locked --manifest-path lectures/03-borrowing-and-lifetimes/examples/demo/Cargo.toml --bin borrow_rules
```

動作例には、本文の節に対応する実行プログラムが四つ用意してあります。

![この講座で育てるCLI：logsumの表（列：プログラム・対応する節・内容）](figures/tables/table-08.png)

表で参照しているもの：[borrow_rules](../examples/demo/src/bin/borrow_rules.rs)、[reborrow](../examples/demo/src/bin/reborrow.rs)、[slices](../examples/demo/src/bin/slices.rs)、[record_view](../examples/demo/src/bin/record_view.rs)

## 13. テストは何を確かめているか

演習の関数を実装するときに目標になるのが、配布したテストです。[requirements.rs](../solutions/reference/tests/requirements.rs)の10件は、それぞれ違う誤った実装を見つけられるように選んであります。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-09.png)

表の三列目「見つけたい誤実装」を見ると、第1回・第2回と同じく、それぞれのテストが特定の誤りを狙っていることが分かります。その中で、`longest_outlives_views`だけは少し性質が違います。このテストは、誤った実装に対して実行時に失敗するのではなく、そもそもコンパイルが通らなくなるのです。つまり、寿命についての誤りは、テストを実行する前に、型によって見つかります。型で守れることは型で守り、値で確かめるべきことはテストで確かめる、というように役割を分けているわけです。

## 14. 演習・事後課題・設計課題

最後に、この回で取り組む課題をまとめておきます。

授業内の演習の内容は、この回の最後の[演習問題](#演習問題)にあります。`starter`の初期状態では、`cargo check`は成功し、`cargo test`の`requirements`は、0件成功・6件失敗・4件保留になります。この失敗は、未実装の`todo!`を実行しているせいで起きているもので、配布したときに意図した状態です。テスト名を指定しながら、一つずつ実装を進めてください。

```sh
cd lectures/03-borrowing-and-lifetimes/exercises/starter
cargo test --locked split_ascii
```

診断の例は、全部で七つ用意してあります。実行する前に、それぞれのファイルが、どの行で何番のエラーになるかを予想して書き留めておき、その後で実際に確かめてください。各ファイルの先頭のコメントには答えが書いてあるので、予想を書き終えるまでは開かないようにします。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、`longest_message`と`normalize_level`の実装と、自分でのテストの追加です。詳しくは[事後課題](../assignments/homework.md)にあります。

設計課題では、関数のシグネチャも自分で決めてもらいます。「ログ全体の`&str`を受け取って、`ERROR`の行だけを返す関数」を、二通りの方法で書いてください。一つは参照を返す版、もう一つは所有する値を返す版です。それぞれのシグネチャとテスト、そして、どちらを採用するのかとその理由を、[設計課題の説明](#設計課題)に沿って提出します。第10節で見た、参照を持つ構造体と所有する構造体の比べ方が、そのまま判断の手がかりになるはずです。

## 15. まとめと次回

この回で学んだことを、次の三つにまとめて振り返っておきます。

- 参照は「`&mut` が一つ」か「`&` が何個でも」。期間は最後の使用で終わる。
- 読むだけなら `&str` や `&[T]` で受け取る。何を変更するかで `&mut` の型を選ぶ。
- 寿命注釈は参照同士の関係を書く。寿命のエラーは、データを誰が持つかを見直す合図。

一方で、今回は扱わなかったこともあります。高階ライフタイム（`for<'a>`）、自分自身を参照する構造体、`'static`境界の詳しい意味などは、発展的な内容なので、この講座では扱いません。

次回は、型を使ってデータと状態を表す方法を学びます。今回の`LineView`は、レベルを`&str`のまま持っていました。そのため、`"INFO"`も`"info"`も`"TRACE"`も、すべて同じ型の値として扱われていました。これを`Level`という列挙型にすると、何が読みやすくなり、どんな誤りを型で防げるようになるのか。次回は、それを考えていきます。

## 一次資料

- [The Rust Programming Language 4.2 References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)：共有参照と可変参照、借用の規則。
- [The Rust Programming Language 4.3 The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)：`&str` と `&[T]`。
- [The Rust Programming Language 10.3 Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)：寿命注釈、省略規則、参照を持つ構造体。
- [The Rust Reference: Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)：省略規則の正式な定義。
- [std::primitive::str](https://doc.rust-lang.org/std/primitive.str.html)：`len`、`get`、`char_indices`、`split_once`。
- [std::vec::Vec::retain](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.retain)：反復しながら要素を削除する標準の方法。

## 演習問題

共通CLI `logsum` の最初のmodule `line` を作る。ログの一行を所有したまま、区切りの左右を参照として取り出す。加工したいときだけ可変参照を渡す。

### 実装の契約

今回は `logsum` の最初の回なので、前回からの持ち越しはない。対象は `src/line.rs` の四つの関数で、`src/main.rs` はそれらを呼んで表示するだけの入口になっている。

#### split_line

split_onceで最初の | だけを分け、左右を trim してから空を調べる。返す `LineView` の二つのフィールドは入力の一部への参照で、to_ownedやcloneで複製しない。レベルが正しい表記かどうかの検証は第4回へ残す。

#### content_lines

lines で行に分け、trim したうえで空行と `#` で始まる行を除く。`Vec` は新しく作るが、要素は入力を借りる `&str` のまま。

#### longest_message

スライスの借用と、要素が指す本文の寿命を書き分ける。戻り値に `'a` を付け、同じ長さなら先に現れた方を返す。空なら `None`。

#### normalize_level

&mut Stringを受け取り、呼び出し元が所有し続ける文字列を大文字にそろえる。長さが変わりうるので、&mut strへの置換は適切ではない。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の7つの診断例について、拒否される行と理由を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。

### 設計課題

シグネチャもテストも自分で決める課題です。starter とは別に、自分で `cargo new --lib` したpackageで取り組みます。

「ログ全体の `&str` を受け取り、`ERROR` の行のメッセージだけを返す関数」を二通り書いてください。

1. 参照を返す版：戻り値の要素が入力の一部を指す。
2. 所有する値を返す版：戻り値が入力より長く使える。

提出するもの：

- 二つのシグネチャと実装。寿命注釈を書いた場合は、その理由。
- それぞれのテスト。空入力、`ERROR` がない入力、メッセージに `|` を含む行を必ず入れる。
- 呼び出し側のコード例。参照を返す版で、入力を先に破棄しようとするとどの診断になるかも試す。
- どちらを採用するかの判断。「読み込んだその場で表示する」場合と「関数の外へ返して保持する」場合で答えが変わるかを書く。

正解は一つではありません。評価するのは、型の選択と、その理由の説明が一致しているかです。
