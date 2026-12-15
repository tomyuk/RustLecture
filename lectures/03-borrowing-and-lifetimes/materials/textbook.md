# 第3回 講義テキスト：借用・スライス・ライフタイム

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改稿: 2026-12-14 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

第2回では、`String` を関数へ渡すと所有権が移り、呼び出し元では使えなくなることを見ました。長さを数えるだけの関数に所有権を渡し、戻り値で返してもらう書き方は、正しく動きますが不便です。今回の問いは「値を所有せずに、安全に利用するにはどうするか」です。

答えは借用です。参照を渡して、所有者はそのまま呼び出し元に残します。Rustのコンパイラは、参照が参照先より長く生きないこと、そして読む参照と書く参照が同時に使われないことを検査します。この二つの規則が分かれば、今回出てくるエラーのほとんどは読めるようになります。

この本文は、授業中の参照と授業後の自習を兼ねています。授業ではコード例と演習を中心に進め、迷ったときに該当する節へ戻ってください。図の矢印や枠は概念の関係を表したもので、メモリ上の配置を描いたものではありません。

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 第2回の確認：所有権を渡すと何が起きたか |
| 15〜45分 | 共有参照と可変参照、借用の競合、最後の使用 |
| 45〜70分 | `String` と `&str`、`Vec<T>` と `&[T]`、UTF-8の境界 |
| 70〜105分 | 演習：借用を使った文字列解析 |
| 105〜120分 | ライフタイムの省略と注釈、参照を持つ構造体 |

この回を終えると、次のことができるようになります。

- 共有参照 `&T` と可変参照 `&mut T` を使い分け、借用の競合を説明できる。
- 借用がどこで終わるかを、最後の使用箇所から読める。
- 読むだけの関数を `&str` や `&[T]` で受け取るように設計できる。
- ライフタイム注釈が「参照同士の関係」を表すもので、寿命を延ばさないことを説明できる。

## 1. 所有権を渡さずに使いたい

まず、第2回の書き方を振り返ります。長さを数えるだけの関数に `String` を渡すと、所有権が移ります。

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

動きますが、読むだけの関数に毎回この受け渡しを書くのは煩雑です。参照を使うと次のようになります。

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

関数が終わった後も `line` を使えるのは、所有権が「戻ってきた」からではありません。最初から移っていないからです。よくある誤解は、借用を「一時的に所有権を貸して、返してもらう」ことだと捉えることです。所有者は一度も変わらず、関数が受け取るのは参照という別の値です。

Python・Ruby・Javaでは、オブジェクトを引数に渡すと参照が共有されます。この点だけを見ると、Rustの `&` は見慣れた仕組みです。違うのは、その参照について「いつまで使えるか」と「誰が書き換えられるか」をコンパイラが追跡することです。

![借用：所有者は移さず、参照を渡す。呼び出し元：Stringを所有し続ける。共有参照 &str：読む処理へ一時的に渡す。戻り値の参照：元の文字列が有効な範囲で使う](figures/borrow-owner.png)

図1：借用では所有者は移らない。関数へ渡るのは参照で、戻り値が参照なら、元の文字列が有効な間だけ使える。

## 2. 借用の規則は一文で言える

借用の規則は、次の一文にまとまります。

> ある値について、同時に使える参照は「`&mut` が一つ」か「`&` が何個でも」のどちらかである。そして、どの参照も参照先より長くは生きられない。

| 同時に使おうとする組み合わせ | 許されるか | 理由 |
| --- | --- | --- |
| `&` と `&` | 許される | どちらも読むだけなので、互いの前提を壊さない |
| `&mut` と `&` | 許されない | 読んでいる途中で中身が変わり得る |
| `&mut` と `&mut` | 許されない | 二か所からの書き込みが互いの前提を壊す |
| 参照と、参照先の破棄やムーブ | 許されない | 参照先がなくなる |

共有参照はいくつ作ってもかまいません。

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

この規則の目的は、Javaの `ConcurrentModificationException` や、Pythonでリストを反復しながら要素を削除したときの不思議な結果のような問題を、実行前に防ぐことです。この点は第5節で、三つの言語と並べて確かめます。

`&T` を「中身が絶対に変わらない」という意味に広げすぎないでください。`Cell` や `Mutex` のような内部可変性を持つ型では、共有参照からでも中身を変更できます。ただし、それは型が別の仕組みで安全を保証しているからです。今回扱う `String` や `Vec` では、変更には `&mut` が必要です。

## 3. 借用は最後の使用で終わる

借用がいつ終わるかは、中括弧ではなく、その参照が最後に使われる場所で決まります。この仕組みを非字句的ライフタイム（Non-Lexical Lifetimes、NLL）と呼びます。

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

`view` という名前はブロックの終わりまで見えています。しかし、その後で `view` を使っていないので、借用は `println!` の行で終わっています。名前が見えていることと、借用がまだ必要であることは別の話です。

最後の `println!` を `view` の表示に変えると、コンパイルできなくなります。配布している [examples/diagnostics/rejected.rs](../examples/diagnostics/rejected.rs) がその例です。

```rust,compile_fail,E0502
fn main() {
    let mut s = String::from("INFO");
    let view = &s; // 共有借用の開始
    s.push_str("!"); // ここで可変借用が必要になる。view はまだ後で使われる
    println!("{view}"); // view の最後の使用。借用はここまで続いている
}
```

診断は `error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable` です。診断には三つの場所が示されます。共有借用を作った行、可変借用が必要になった行、そして共有借用を後で使っている行です。直し方を考えるときは、三つ目の行が手掛かりになります。表示を変更より前に移すか、変更後の値を新しく借りて表示するかを、意図に合わせて選びます。

![最後の使用箇所と変更箇所を比べる。共有参照を作る：let view = &record。変更しようとする：viewを後で使うなら競合する。viewを最後に使う：この順序がE0502の手掛かり](figures/borrow-period.png)

図2：借用の期間は、作った場所から最後に使う場所まで。変更がその間に入ると E0502 になる。

よくある誤解は、借用が終わると値も破棄されると考えることです。参照の期間が終わっても、所有者の `text` は関数の終わりまで生きています。借用の期間と、所有値が破棄される時点は別々に決まります。

## 4. 可変参照は同時に一つ

`&mut T` を受け取る関数は、その参照を通じて値を変更できます。呼び出し側では、変数を `let mut` で宣言し、`&mut` を付けて渡します。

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

可変参照を二回作ること自体は問題になりません。問題になるのは、二つの可変参照が使われる期間が重なるときです。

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

`first` を `second` の後でも使うと、期間が重なります。これが [two_mutable.rs](../examples/diagnostics/two_mutable.rs) の E0499 です。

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

よくある誤解は「可変参照はプログラム全体で一つしか作れない」と覚えることです。制約がかかるのは同じ値に対して、同じ期間に使う場合だけです。別々の値であれば、それぞれへの可変参照を同時に持てます。

もう一つ、慣れるまで不思議に見える例があります。`&mut` を関数へ渡した後でも、同じ可変参照をまた使えるのです。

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

`&mut String` は `Copy` ではないので、本来なら一度渡すとムーブされるはずです。しかし関数の引数として渡すとき、コンパイラは `&mut *handle` という短い借用を作り直します。これを再借用と呼びます。関数の呼び出しが終わると再借用も終わるので、`handle` を続けて使えます。

## 5. コレクションへの参照を持ったまま変更しない

ここまでの規則が、実際のコードで最も効いてくる場面を見ます。先頭要素への参照を覚えておき、列に要素を追加してから表示するコードです。PythonやJavaでは普通に書けます。

```rust,compile_fail,E0502
fn main() {
    let mut levels = vec![String::from("INFO"), String::from("WARN")];
    let first = &levels[0]; // 要素への共有借用
    levels.push(String::from("ERROR")); // push は再確保で要素を移動させ得るので、可変借用が要る
    println!("first={first}"); // first はまだ使われている
}
```

[push_while_borrowed.rs](../examples/diagnostics/push_while_borrowed.rs) は E0502 で拒否されます。`Vec` は容量が足りなくなると、より大きな領域を確保して要素を移します。移った後も古い場所を指し続ける参照は、解放済みのメモリを指すことになります。Rustはこれを、`push` が `&mut self` を要求するという型の規則だけで防いでいます。

同じ種類の問題は、他の言語でも起きます。ただ、発見されるのが実行時で、しかも必ず発見されるとは限りません。Pythonでは、リストを反復しながら要素を削除すると、例外は出ずに一部の要素が残ります。

<!-- compare -->
```python
levels = ["INFO", "DEBUG", "DEBUG", "WARN"]
for level in levels:
    if level == "DEBUG":
        levels.remove(level)  # 反復中のリストを変更している
print(levels)  # ['INFO', 'DEBUG', 'WARN']：二つ目の DEBUG が残る
assert levels == ["INFO", "DEBUG", "WARN"]
```

Javaの `ArrayList` は、反復中の変更を検出すると `ConcurrentModificationException` を送出します。ただし検出は実行時で、要素の数や位置によっては検出されずに終わることもあります。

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

Rustで同じことをしようとすると、反復が `levels` を借用している間に `levels.remove` が `&mut` を要求するので、コンパイルが通りません。Rustでの書き方は、「条件に合うものだけを残す」と宣言する `retain` です。

<!-- standalone -->
```rust
fn main() {
    let mut levels = vec!["INFO", "DEBUG", "DEBUG", "WARN"];
    levels.retain(|level| *level != "DEBUG"); // 反復と削除を Vec 自身が一度に行う
    assert_eq!(levels, ["INFO", "WARN"]);
}
```

参照を持ったまま変更したくなったときは、次の三つを順に検討します。

1. 順序を入れ替える。参照を使い終えてから変更する。
2. 参照の代わりに位置（インデックス）を覚える。変更後に改めて読む。
3. 必要な値だけを複製する。`let first = levels[0].clone();` のように、所有する値として持つ。

`clone` は最後の手段ではありませんが、最初の手段でもありません。複製するのは、元の値と独立して持ち続ける必要があるときです。

## 6. `String` と `&str`、`Vec<T>` と `&[T]`

`String` は文字列のデータを所有する型で、`&str` は文字列のどこかを指す参照です。`&str` は「どこから」と「何バイト」という二つの情報を持ち、文字列リテラル、`String` の全体、その一部のどれでも指せます。

読むだけの関数は `&String` ではなく `&str` で受け取ると、呼び出し側の選択肢が広がります。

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

`&String` を `&str` として渡せるのは、参照外し型強制（deref coercion）という自動変換のおかげです。同じ関係が `Vec<T>` と `&[T]` の間にもあります。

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

| 所有する型 | 借りて読む型 | 借りて変更する型 |
| --- | --- | --- |
| `String` | `&str` | `&mut String`（長さが変わる）、`&mut str`（長さを変えない） |
| `Vec<T>` | `&[T]` | `&mut Vec<T>`（要素数が変わる）、`&mut [T]`（要素数を変えない） |

変更する場合は、どんな変更をするかで型を選びます。末尾に追加すると長さが変わるので、`&mut str` では足りず `&mut String` が必要です。並べ替えのように要素数を変えない変更なら `&mut [T]` で十分です。

ここで、他の言語の部分文字列と比べておきます。Pythonの `line[:4]` は新しい文字列を作ります。Rubyの `line[0, 4]` も新しい `String` を返し、元の文字列は `<<` でその場で書き換えられます。

<!-- compare -->
```python
line = "INFO|起動"
level = line[:4]  # 新しい str が作られる（元の文字列とは別の値）
assert level == "INFO"
assert len(line) == 7  # Python の len は文字数
assert len(line.encode("utf-8")) == 11  # UTF-8 のバイト数は別に数える
print(level)
```

<!-- compare -->
```ruby
line = +"INFO|起動"   # + で変更可能な文字列にする
level = line[0, 4]     # 新しい String が作られる
line << " [checked]"   # 元の文字列をその場で変更できる
raise unless level == "INFO"
raise unless line.bytesize == 21
puts level, line
```

Javaの `substring` も、現在の実装では新しい文字列を作ります。Rustの `&line[..4]` は複製をせず、元の `String` の一部を指すだけです。その代わり、元の `String` が生きている間しか使えません。複製しない利点と、寿命の制約が、セットになっています。

## 7. UTF-8 ではバイト境界を自分で選ばない

`String` や `&str` の `len` は、文字数ではなくバイト数を返します。日本語の多くの文字は UTF-8 で3バイトなので、`"記録".len()` は6です。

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

`&text[..1]` のように添字で直接切ると、文字の途中ではパニックします。コンパイラの借用検査は、範囲が文字の境界にあるかまでは調べません。境界が分からない位置で切るときは、失敗を `None` で受け取れる `get` を使うか、`char_indices` で境界を求めます。

よくある誤解は「日本語は3バイトだから、3ずつ進めばよい」と考えることです。絵文字は4バイト、半角英数字は1バイトです。結合文字のように、人が一文字と感じるものが複数の `char` からなる場合もあります。今回の `split_line` は区切り文字 `|` を `split_once` で探すので、境界の計算を自分で書く必要がありません。

## 8. 入力の一部を返す関数と、省略規則

入力の一部への参照を返す関数から始めます。次の `split_pair` は、一行のログを最初の `|` で左右に分け、二つの `&str` を返します。配布コードの `split_line` は、これを第10節の構造体 `LineView` に包んだものです。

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

戻り値の `&str` には寿命注釈がありません。省略しても、コンパイラは次の三つの規則で関係を推論します。

| 規則 | 内容 | `split_pair` への当てはめ |
| --- | --- | --- |
| 1 | 参照の引数それぞれに、別々の寿命が付く | `line` に `'a` が付く |
| 2 | 参照の引数が一つだけなら、戻り値の参照はその寿命になる | 戻り値の二つの `&str` も `'a` |
| 3 | メソッドで `&self` か `&mut self` があれば、戻り値は `self` の寿命になる | 該当しない |

省略せずに書くと `fn split_pair<'a>(line: &'a str) -> Option<(&'a str, &'a str)>` です。「戻り値は `line` が有効な間だけ使える」という意味になり、呼び出し側はこの約束に従います。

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

`?` は `Option` にも使えます。`split_once` が `None` を返したら、`split_pair` もその場で `None` を返します。第5回では同じ `?` を `Result` に使い、「なぜ読めなかったか」も返すようにします。

## 9. 寿命注釈は関係を書く。寿命を延ばすものではない

引数の参照が二つあると、省略規則の2が使えません。`longer` は、二つの入力のうちバイト数が長い方を返します。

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

`'a` は「何秒生きる」のような長さではありません。呼び出しごとに、コンパイラが「`left` も `right` も有効な範囲」を `'a` として選びます。片方を先に破棄すると、その範囲は狭まります。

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

[outlive.rs](../examples/diagnostics/outlive.rs) は E0597 で拒否されます。実際に返るのは `left` なので、実行すれば問題は起きないように見えます。しかしコンパイラは実行時の値ではなく、関数の型の約束で判断します。`longer` の型は「どちらを返すか分からない」と宣言しているので、`right` の寿命にも縛られるのです。

逆に、注釈を片方の引数にだけ付けた `fn longer<'a>(left: &'a str, right: &str) -> &'a str` は、関数の定義そのものが E0621（explicit lifetime required in the type of `right`）で拒否されます。`right` を返す分岐があるのに、`right` と戻り値の関係が型に書かれていないからです。診断の `help:` は、`right` にも `'a` を付ける修正を示します。

注釈を書いても、関数の中で作った値への参照を返すことはできません。

```rust,compile_fail,E0515
fn make_label<'a>(level: &'a str) -> &'a str {
    let owned = format!("[{level}]"); // owned はこの関数の終わりで破棄される
    &owned
}

fn main() {
    println!("{}", make_label("INFO"));
}
```

[return_local.rs](../examples/diagnostics/return_local.rs) の E0515 は、注釈を正しく書いても消えません。この場合の正しい直し方は、参照ではなく所有する値 `String` を返すことです。

<!-- standalone -->
```rust
fn make_label(level: &str) -> String {
    format!("[{level}]") // 新しく作った値は、所有権ごと呼び出し元へ渡す
}

fn main() {
    assert_eq!(make_label("INFO"), "[INFO]");
}
```

![戻り値は参照元より長く使えない。left と right：両方が有効な範囲を確認する。longerで選ぶ：参照を返す。新しい所有値は作らない。返された参照：共通の利用可能範囲で使用する](figures/lifetime-contract.png)

図3：`longer` の戻り値は、`left` と `right` の両方が有効な範囲でだけ使える。

よくある誤解は、エラーが出たら `'static` を付ければ解決すると考えることです。`'static` は「プログラムの終わりまで有効」という約束なので、関数内で作った `String` への参照には付けられません。寿命のエラーは、注釈の書き方ではなく、データを誰が持つかの設計を見直す合図です。

## 10. 参照を持つ構造体

構造体のフィールドにも参照を持たせられます。そのときは構造体に寿命パラメータを付けます。ログ全体を一つの `String` として読み込み、各行を複製せずに分解する例です。配布コードの `LineView` と同じ形です。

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

参照を持つ構造体と、所有する構造体には次の違いがあります。

| 観点 | `LineView<'a>`（参照を持つ） | `Record { message: String, .. }`（所有する） |
| --- | --- | --- |
| 作るときの複製 | なし | 各フィールドを複製する |
| 使える期間 | 元のテキストが有効な間だけ | 制限なし |
| 向いている場面 | 読み込んだその場で集計・表示する | 別の関数や後の処理へ渡して保持する |

第4回で作る `Record` は所有する形です。ファイルから読み込んだ内容を、読み込み処理の外へ返して使い続けるからです。どちらが正しいかではなく、データをどこまで持ち運ぶかで選びます。

参照を持つ構造体を引数に取る関数では、「どの寿命を返すか」をもう一段細かく書けます。配布コードの `longest_message` は、`LineView` のスライスから一番長いメッセージを返します。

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

引数 `views: &[LineView<'a>]` には寿命が二つ含まれています。スライスを借りている期間（省略されて名前のない寿命）と、要素が指す本文の期間 `'a` です。戻り値に `'a` を付けたので、結果は短い方のスライスの借用には縛られません。もし `fn longest_message(views: &[LineView]) -> Option<&str>` と省略して書くと、省略規則2によって戻り値はスライスの借用に結び付き、上の `main` はブロックの外で `found` を使えなくなります。よくある誤解は、寿命注釈は省略できるならいつも省略した方がよいと思い込むことです。省略規則が選ぶ関係と、関数が実際に保証したい関係が違うときは、注釈で書き分けます。

実行できる版は [record_view.rs](../examples/demo/src/bin/record_view.rs) にあります。

## 11. 借用したまま、別スレッドへ渡せるか

最後に、第9回へつながる問いを置いておきます。借りている文字列の長さを、別のスレッドで数えたいとします。

```rust,compile_fail,E0373
use std::thread;

fn main() {
    let line = String::from("INFO|起動");
    let handle = thread::spawn(|| line.len()); // spawn したスレッドは main より長く動き得る
    println!("{}", handle.join().unwrap());
}
```

[thread_borrow.rs](../examples/diagnostics/thread_borrow.rs) は E0373 で拒否されます。`thread::spawn` で起動したスレッドは、起動した関数より長く動き続けるかもしれません。そうなると `line` への参照が、破棄された後の値を指してしまいます。

このコードは、`join` で終了を待っているので実際には安全です。それをコンパイラに伝える方法が `std::thread::scope` で、第9回で扱います。今回の規則「参照は参照先より長く生きられない」が、スレッドの場面でもそのまま使われていることを覚えておいてください。

## 12. この講座で育てるCLI：logsum

第3回から第10回まで、演習では一つのコマンドラインツール `logsum` を少しずつ育てます。入力は `LEVEL|message` 形式のUTF-8のログで、最後には複数のファイルを並行して読み、レベル別の件数と頻出メッセージを出すCLIになります。第11〜13回では、このCLIへの機能追加をAIと協働して行い、第13回で発表します。

| 回 | 足すmodule | 足す機能 |
| --- | --- | --- |
| 3 | `line` | 一行を借用のまま切り分ける |
| 4 | `model` | `Level`・`Record`・処理状態 `RunState` を型で表す |
| 5 | `error`・`parse` | 読めない理由を型で返し、止めるか続けるかを選ぶ |
| 6 | `summary`・`sink` | 集計し、出力先を trait で差し替える |
| 7 | `query` | 絞り込み・数え上げ・頻出メッセージをイテレータで書く |
| 8 | `cli`・`app`・`output` | 引数解析、JSON出力、統合テスト |
| 9 | `batch` | 複数ファイルをスレッドで並行に読む |
| 10 | `fetch` | 待ち時間に上限を付けた非同期の読み込み |

各回の `starter` は、前回の完成例に、その回で書く関数を `todo!` として加えたものです。前回の自分の解答から始めても構いません。その場合は、その回の `src` のmoduleと `tests/requirements.rs` を自分のpackageへコピーします。配布する `starter` は、前回の課題が終わっていなくても今回の内容に取り組めるようにするためのものです。

今回の完成例は [solutions/reference/src/line.rs](../solutions/reference/src/line.rs) にあります。四つの関数の役割は次のとおりです。

| 関数 | 受け取るもの | 返すもの | この関数で確かめること |
| --- | --- | --- | --- |
| `split_line` | `&str` | `Option<LineView<'_>>` | 入力の一部を返す。複製しない。省略規則 |
| `content_lines` | `&str` | `Vec<&str>` | `Vec` は新しく作るが、要素は入力を借りる |
| `longest_message` | `&[LineView<'a>]` | `Option<&'a str>` | スライスの借用と、要素が指す本文の寿命を書き分ける |
| `normalize_level` | `&mut String` | なし | 所有権を取らずに変更する。長さが変わるので `&mut String` |

`split_line` でよくある誤りは、`LineView` のフィールドを `String` にして `to_owned()` で複製してしまうことです。テストの多くは通りますが、呼び出しごとに二回の複製が起き、型からも「入力の一部を返す」という意味が消えます。テスト `split_borrows_from_input` は、返された `&str` が入力の範囲内を指しているかをポインタで確かめ、この誤りを見つけます。

`normalize_level` でよくある誤りは、引数を `level: String` にして新しい `String` を返す形にすることです。これは第2回の書き方で、間違いではありません。ただし今回の契約は「呼び出し元が持ち続ける値をその場で変更する」です。`&mut str` を受け取る形にすると、大文字化で長さが変わる場合を扱えません。

`longest_message` でよくある誤りは、寿命注釈を省略することです。第10節のとおり、省略すると戻り値がスライスの借用に結び付き、事後課題のテスト `longest_outlives_views` がコンパイルできなくなります。

実行の入口 [main.rs](../solutions/reference/src/main.rs) は、固定の本文を `content_lines` と `split_line` で切り分け、レベルを `normalize_level` でそろえて表示します。`LineView` のレベルは借用なので、書き換える前に `to_string()` で所有する `String` を作っています。

```sh
cargo run --locked --manifest-path lectures/03-borrowing-and-lifetimes/examples/demo/Cargo.toml
cargo run --locked --manifest-path lectures/03-borrowing-and-lifetimes/examples/demo/Cargo.toml --bin borrow_rules
```

動作例には、本文の節に対応する実行プログラムが四つあります。

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [borrow_rules](../examples/demo/src/bin/borrow_rules.rs) | 2〜4 | 共有参照、最後の使用、可変参照を順に作る |
| [reborrow](../examples/demo/src/bin/reborrow.rs) | 4 | `&mut` を渡した後も使える理由 |
| [slices](../examples/demo/src/bin/slices.rs) | 6〜7 | `&str` と `&[T]`、バイト数と文字数 |
| [record_view](../examples/demo/src/bin/record_view.rs) | 10 | `logsum` の `LineView` を使い、参照を持つ構造体と所有する値を比べる |

## 13. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `split_ascii` | 最初の区切りで分ける | 区切りを探さない | 授業内 |
| `split_japanese_and_trim` | 日本語を保持し、前後の空白を除く | バイト位置を固定で切る。`trim` を忘れる | 授業内 |
| `split_rejects_missing_or_empty` | 区切りなし・空の側は `None` | `unwrap` でパニックする。片側だけ検査する | 授業内 |
| `split_keeps_later_separators` | 後続の `|` はメッセージに残す | `split` で全部分ける | 授業内 |
| `split_borrows_from_input` | 戻り値が入力の範囲を指す | `to_owned` で複製する | 授業内 |
| `content_lines_skip_blank_and_comments` | 空行と `#` 行を除く | 空白だけの行を残す | 授業内 |
| `longest_prefers_first_on_tie` | 同じ長さなら先の方 | `>` と `>=` の取り違え | 事後課題 |
| `longest_outlives_views` | スライスを捨てても結果が使える | 寿命注釈を省略する | 事後課題 |
| `longest_of_empty` | 空なら `None` | 先頭要素を `unwrap` する | 事後課題 |
| `normalize_in_place` | 元の `String` が変わる | 新しい値を作って捨てる | 事後課題 |

`longest_outlives_views` は、誤った実装だと実行時に失敗するのではなく、コンパイルが通りません。寿命の誤りは、テストを実行する前に型で見つかります。型で守れることは型で、値で確かめることはテストで、と役割を分けています。

## 14. 演習・事後課題・設計課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。`starter` の初期状態では、`cargo check` は成功し、`cargo test` の `requirements` は0件成功・6件失敗・4件保留になります。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。テスト名を指定して一つずつ実装してください。

```sh
cd lectures/03-borrowing-and-lifetimes/exercises/starter
cargo test --locked split_ascii
```

診断例は七つあります。実行する前に、どの行で何番のエラーになるかを予測して書き、その後で確かめます。各ファイルの先頭のコメントに答えが書いてあるので、予測を書くまでは開かないでください。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は `longest_message` と `normalize_level` の実装と、独自テストの追加です。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題では、シグネチャも学習者が決めます。「ログ全体の `&str` を受け取り、`ERROR` の行だけを返す関数」を二通り書いてください。一つは参照を返す版、もう一つは所有する値を返す版です。それぞれのシグネチャ、テスト、そしてどちらを採用するかの理由を、[設計課題の説明](../exercises/README.md#設計課題) に沿って提出します。

## 15. まとめと次回

今回の要点は三つです。

- 参照は「`&mut` が一つ」か「`&` が何個でも」。期間は最後の使用で終わる。
- 読むだけなら `&str` や `&[T]` で受け取る。何を変更するかで `&mut` の型を選ぶ。
- 寿命注釈は参照同士の関係を書く。寿命のエラーは、データを誰が持つかを見直す合図。

今回扱わなかったものもあります。高階ライフタイム（`for<'a>`）、自己参照する構造体、`'static` 境界の詳しい意味は、発展編の内容です。

次回は、型によってデータと状態を表します。今回の `LineView` はレベルを `&str` のまま持っていたので、`"INFO"` も `"info"` も `"TRACE"` も同じ型の値でした。これを `Level` という列挙型にすると、何が読みやすくなり、何を型で防げるようになるかを考えます。

## 一次資料

- [The Rust Programming Language 4.2 References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)：共有参照と可変参照、借用の規則。
- [The Rust Programming Language 4.3 The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)：`&str` と `&[T]`。
- [The Rust Programming Language 10.3 Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)：寿命注釈、省略規則、参照を持つ構造体。
- [The Rust Reference: Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)：省略規則の正式な定義。
- [std::primitive::str](https://doc.rust-lang.org/std/primitive.str.html)：`len`、`get`、`char_indices`、`split_once`。
- [std::vec::Vec::retain](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.retain)：反復しながら要素を削除する標準の方法。
