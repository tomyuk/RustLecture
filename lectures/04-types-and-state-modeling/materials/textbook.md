# 第4回 講義テキスト：型によるデータと状態の表現

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第3回で書いた`split_record`は、ログの一行を`Option<(&str, &str)>`という、汎用的な型で返していました。これでも動きはします。しかし、返ってきた二つの`&str`のうち、どちらが重要度で、どちらがメッセージなのかは、型を見ても分かりません。それを知るには、関数の説明を読むか、中身のコードを読むしかないのです。そこで今回は、データや状態に、名前の付いた型を与えることを考えます。

今回の中心になる問いは、「許されない状態を、型によって作りにくくできるか」です。たとえば、ログを集計するジョブには、「未開始」「実行中」「完了」「失敗」という状態があり、完了したときには件数を、失敗したときにはその理由を持つ、としましょう。これを、状態を表すフラグと、あってもなくてもよいフィールドの組み合わせで表すと、「実行中なのに件数を持っている」「失敗なのに理由がない」といった、矛盾した値が作れてしまいます。Rustの`enum`は、状態ごとに別々のデータを持たせることができるので、そうした矛盾した値を、そもそも作れない型を書くことができます。

ほかの言語と比べておくと、Javaの`enum`もデータを持つことはできますが、すべての値が同じフィールドを持つことになります。Rustの`enum`に近いのは、Java 21のシールドインターフェースとレコードの組み合わせや、Kotlinの`sealed class`、TypeScriptの判別共用体です。PythonとRubyには、直接これに対応するものがなく、慣習や型ヒントによって表すことになります。

この本文も、授業中の参照と授業後の自習を兼ねています。各節のコード例は、そのまま単独でコンパイルして実行できるようにしてあります。授業の時間配分は次のとおりです。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- `struct` でデータをまとめ、`impl` に関連関数とメソッドを定義できる。
- `derive` で何が使えるようになるかを説明できる。
- 状態ごとに必要なデータを持つ `enum` を設計し、`match` で網羅的に扱える。
- 値の不在を、0や-1のような特別な値ではなく `Option` で表せる。
- 不正な値を作らせない設計（スマートコンストラクタ、型状態）の考え方を説明できる。

## 1. フラグと任意のフィールドで状態を表すと

型を工夫するとどうよくなるのかを見るために、まずは、型の工夫をしない書き方から見ておきます。Pythonで集計ジョブの状態を表そうとすると、次のような書き方になりがちです。

<!-- compare -->
```python
from dataclasses import dataclass

@dataclass
class Job:
    status: str = "pending"  # "pending" / "running" / "done" / "failed"
    count: int | None = None  # done のときだけ意味がある
    reason: str | None = None  # failed のときだけ意味がある

ok = Job(status="done", count=3)
odd = Job(status="running", count=3)  # 実行中なのに件数がある
typo = Job(status="dnoe", count=3)  # 綴りの誤り
broken = Job(status="failed")  # 失敗なのに理由がない
for job in (ok, odd, typo, broken):
    print(job)
```

このコードでは、四つの値がどれも作れてしまい、作った時点では、実行しても何も起きません。矛盾が表に出てくるのは、もっと後になってからです。たとえば、どこか別の場所で、`job.count`が`None`のまま足し算をしようとしたときに、初めて例外として現れます。そのときには、どこで矛盾した値が作られたのかを探すのに苦労することになります。

Javaでも、`String status`と`Integer count`というフィールドを持つクラスにすると、同じことが起こります。`count`が`null`なのか`0`なのかは、`status`を見てみないと判断できません。

これに対するRustの答えは、「状態ごとに、持つデータが違う」ということを、そのまま型に書いてしまうことです。

<!-- standalone -->
```rust
#[derive(Debug)]
enum JobState {
    Pending,
    Running,
    Done { count: usize },      // 完了のときだけ件数を持つ
    Failed { reason: String },  // 失敗のときだけ理由を持つ
}

fn main() {
    let states = [
        JobState::Pending,
        JobState::Running,
        JobState::Done { count: 3 },
        JobState::Failed { reason: "入力不正".into() },
    ];
    for s in &states {
        // 状態ごとに、その状態が持つデータだけを取り出せる
        match s {
            JobState::Done { count } => println!("完了 {count}件"),
            JobState::Failed { reason } => println!("失敗 {reason}"),
            other => println!("{other:?}"),
        }
    }
    // JobState::Running { count: 3 } とは書けない。Running は件数を持たない
    // JobState::Failed {} とも書けない。reason は必須
}
```

この型では、`Running`の状態に件数を持たせる書き方は、構文として存在しません。状態の名前を綴り間違えた場合も、コンパイルエラーになります。つまり、矛盾した値は、実行時に検査して見つけるのではなく、そもそも作ることができないのです。この回では、この考え方を、いくつかの道具を使いながら広げていきます。

二つの書き方で、作れる値の範囲がどう違うのかを図で比べてみます。

![Pythonのフィールドの組み合わせでは、意味のある値のほかに、実行中なのに件数がある値、綴りを誤った状態、理由のない失敗も作れ、使った時点で初めて見つかる。enumのJobStateでは、作れる値はPending、Running、Done、Failedの四つだけで、矛盾した値はコンパイルエラーになる。](figures/flags-vs-enum.png)

図1：フラグと任意のフィールドでは、作れる値が意味のある値より多い。`enum` は両者を一致させる。

## 2. `struct` と `impl`

1章では`enum`の例を先に見ましたが、`enum`の詳しい話に入る前に、もっと基本的な、データをまとめる方法から見ていきます。データをまとめるのに使うのが`struct`です。フィールドに名前を付ける形のほかに、フィールドに名前を付けないタプル構造体や、フィールドを一つも持たないユニット構造体もあります。

<!-- standalone -->
```rust
// 名前付きフィールド
struct Record {
    level: u8,
    message: String,
}

// タプル構造体：フィールドに名前がない。.0, .1 で読む
struct LineNumber(usize);

// ユニット構造体：データを持たない。型の目印として使う
struct Stdout;

impl Record {
    // 関連関数：self を取らない。Record::new(..) と型名で呼ぶ
    fn new(level: u8, message: &str) -> Self {
        Self { level, message: message.to_string() } // 変数名とフィールド名が同じなら省略できる
    }

    // &self：読むだけのメソッド
    fn is_error(&self) -> bool {
        self.level >= 2
    }

    // &mut self：自分を変更するメソッド
    fn redact(&mut self) {
        self.message = "[redacted]".to_string();
    }

    // self：自分を消費するメソッド。呼んだ後、元の値は使えない
    fn into_message(self) -> String {
        self.message
    }
}

fn main() {
    let mut record = Record::new(2, "接続失敗");
    println!("error? {}", record.is_error());
    record.redact();
    let line = LineNumber(42);
    let _sink = Stdout;
    println!("line {}: {}", line.0, record.into_message());
}
```

この例の`impl`の中には、メソッドがいくつか定義されています。ここで注目してほしいのは、メソッドの最初の引数の形です。`&self`、`&mut self`、`self`の三つの形がありますが、これは、第2回と第3回で学んだ、借りて読む、借りて変更する、所有権ごと受け取る、という三つの形そのものです。ですから、メソッドのシグネチャを見れば、そのメソッドが値を読むだけなのか、値を変更するのか、それとも値を消費してしまうのかが分かります。Javaの`this`やPythonの`self`には、こうした区別はありません。

三つのメソッドを呼んだ後に`record`がどうなるかを、図で並べておきます。

![is_errorは&selfで借りて読むので、呼んだ後もrecordを使える。redactは&mut selfで借りて変更するので、recordにmutが必要。into_messageはselfで所有権ごと受け取るので、呼んだ後はrecordを使えない。](figures/self-receivers.png)

図2：`&self`・`&mut self`・`self` は、借りて読む、借りて変更する、所有権ごと受け取る、に対応する。

構造体の値を作るときには、すべてのフィールドを指定する必要があります。また、フィールドを取り出すときには、パターンを使って分解することもできます。

<!-- standalone -->
```rust
#[derive(Debug, Clone)]
struct Window {
    width: u32,
    height: u32,
    title: String,
}

fn main() {
    let base = Window { width: 800, height: 600, title: "log".into() };
    // ..base：残りのフィールドを base から取る。title（String）は移動するので clone しておく
    let wide = Window { width: 1200, ..base.clone() };
    // パターンで分解する。使わないフィールドは .. で無視する
    let Window { width, height, .. } = &wide;
    println!("{width}x{height}");
    println!("{base:?}");
    println!("{}", wide.title);
}
```

二つ目の例では、`..base.clone()`という書き方で、残りのフィールドを別の値から取ってきています。コメントにあるとおり、`title`の`String`は移動してしまうので、ここでは`clone()`したものから取っています。

もう一つ、最初の例の`Record::new`の中に出てきた`Self`についても説明しておきます。`Self`は、「この`impl`の対象になっている型」の別名です。`Record`と書いても同じ意味になりますが、`Self`と書いておけば、型の名前を後で変えたときに、書き換える箇所が少なくて済みます。

## 3. `derive`：よく使う trait を自動で実装する

2章の例には、構造体の定義の前に`#[derive(Debug, Clone)]`という行がありました。これは何のためにあるのでしょうか。

実は、構造体を定義しただけでは、その値を`==`で比べることも、`{:?}`で表示することもできません。そうした操作を使えるようにするには、対応するtraitを実装する必要があります。`#[derive(...)]`を付けると、よく使うtraitの実装を、コンパイラが代わりに書いてくれるのです。どの`derive`で何が使えるようになるのかを、表にまとめておきます。

![derive：よく使う trait を自動で実装するの表（列：derive・使えるようになるもの・条件）](figures/tables/table-02.png)

表の右の列にあるとおり、どの`derive`にも、フィールドについての条件があります。実際にいくつか付けてみた例が、次のコードです。

<!-- standalone -->
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Level {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Stats {
    lines: usize,
    ratio: f64, // f64 は Eq を実装しないので、Stats にも Eq は付けられない
}

fn main() {
    let a = Level::Warn;
    let b = a; // Copy なので複製される
    println!("{a:?} {b:?} {}", a == b);
    println!("{}", Level::Info < Level::Error); // Ord は宣言順

    let s = Stats::default(); // lines: 0, ratio: 0.0
    let t = Stats { lines: 3, ..s.clone() }; // 残りのフィールドを s から取る
    println!("{s:?} {t:?} {}", s == t);
}
```

この中で、`Copy`を付けるかどうかは、意味をよく考えて決めます。`Level`は小さな値で、複製しても困ることがないので、`Copy`にしています。一方、`Record`は`String`を持っているので、そもそも`Copy`にすることはできず、複製したいときは`.clone()`と書く必要があります。第2回で見たとおり、コストのかかる複製は、`.clone()`という形でコードの上に見えるように残ります。これが、`Clone`と`Copy`とを分けている理由です。

もう一つ、表の`PartialEq`と`Eq`の違いにも触れておきます。`f64`を持つ構造体には、`Eq`を付けることができません。それは、`f64`の`NaN`という値が、自分自身とも等しくならないからです。`PartialEq`は「等しいかどうかを判定できる」という約束で、`Eq`は「それに加えて、どの値も自分自身と等しい」という約束です。こうした標準のtraitを自分で実装する方法は、第6回で扱います。

## 4. `enum` は状態ごとに違うデータを持てる

`struct`と`derive`の準備ができたので、1章で見た`enum`に戻ります。1章の`JobState`のように、Rustの`enum`の一つひとつの値、つまりバリアントは、名前付きのフィールド、タプル、データなし、のいずれかの形でデータを持つことができます。`JobState`の四つの状態がそれぞれ何を持っているのかを、図で確かめておきましょう。

![状態ごとに必要なデータを持つ。Pending / Running：完了件数を持たない。Done { count }：0件も正常な完了結果。Failed { reason }：失敗理由のStringを持つ](figures/state-data.png)

図3：`JobState` の四つの状態と、それぞれが持つデータ。

同じ構造を、Java 21で書くとどうなるかも見ておきます。Java 21では、シールドインターフェースとレコードを組み合わせて書けます。そして、`switch`のパターンマッチも、シールドされた型に対しては、すべての場合を扱っているかを検査してくれます。

<!-- compare -->
```java
class Main {
    static String label(JobState s) {
        return switch (s) {
            case Pending p -> "pending";
            case Running r -> "running";
            case Done d -> "done:" + d.count();
            case Failed f -> "failed:" + f.reason();
        };
    }

    public static void main(String[] args) {
        System.out.println(label(new Done(3)));
        System.out.println(label(new Failed("入力不正")));
    }
}

sealed interface JobState permits Pending, Running, Done, Failed {}
record Pending() implements JobState {}
record Running() implements JobState {}
record Done(int count) implements JobState {}
record Failed(String reason) implements JobState {}
```

ただし、Javaでは型が五つに分かれるのに対して、Rustでは一つの`enum`の中に、すべての状態が並びます。また、`enum`の値の大きさは、一番大きいバリアントの大きさに、どのバリアントなのかを示す小さな札（判別子）を足したものになります。値をヒープに割り当てることも、参照をたどる間接参照も必要ありません。

`enum`にも、`struct`と同じように、`impl`でメソッドを定義できます。

<!-- standalone -->
```rust
enum JobState {
    Pending,
    Running,
    Done { count: usize },
    Failed { reason: String },
}

impl JobState {
    // 終わった状態か。Done と Failed をまとめて扱う
    fn is_terminal(&self) -> bool {
        match self {
            JobState::Done { .. } | JobState::Failed { .. } => true,
            JobState::Pending | JobState::Running => false,
        }
    }
}

fn main() {
    let states = [
        JobState::Pending,
        JobState::Running,
        JobState::Done { count: 0 },
        JobState::Failed { reason: "x".into() },
    ];
    let terminal = states.iter().filter(|s| s.is_terminal()).count();
    println!("終わった状態: {terminal}");
    if let JobState::Done { count } = &states[2] {
        println!("完了件数: {count}");
    }
    if let JobState::Failed { reason } = &states[3] {
        println!("失敗理由: {reason}");
    }
}
```

このコードに出てくる`|`は、「どちらかのパターンに一致すれば」という意味で、`{ .. }`は「フィールドの中身は見ない」という意味です。

データを持たない`enum`の場合には、すべての値の一覧を関連定数として持たせたり、文字列から値を作る関連関数を付けたりすることがよくあります。今回の演習で使う`Level`も、この形です。

<!-- standalone -->
```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    // 関連定数：Level::ALL で全値を順に回せる
    const ALL: [Level; 3] = [Level::Info, Level::Warn, Level::Error];

    // 文字列から作る。知らない文字列なら None
    fn parse(text: &str) -> Option<Self> {
        match text {
            "INFO" => Some(Level::Info),
            "WARN" => Some(Level::Warn),
            "ERROR" => Some(Level::Error),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

fn main() {
    for level in Level::ALL {
        // as_str と parse が往復で一致することを確かめる
        assert_eq!(Level::parse(level.as_str()), Some(level));
        print!("{} ", level.as_str());
    }
    println!("\n{:?}", Level::parse("DEBUG"));
}
```

## 5. `match` と網羅性

4章で、`enum`の値を`match`で場合分けする例をいくつか見ました。この`match`には、`enum`と組み合わせたときに特に役立つ性質があります。それが網羅性の検査です。

`match`は、`enum`のすべてのバリアントを扱うことを要求します。一つでも扱い漏れがあると、E0004というエラーになります（[rejected.rs](../examples/diagnostics/rejected.rs)）。

![状態追加で確認したい場所。enumへ状態を追加：新しい選択肢が増える。全状態を明示するmatch：未対応ならコンパイラが指摘。_でまとめるmatch：追加後も意図どおりか人が確認](figures/match-exhaustive.png)

図4：状態を追加したとき、全状態を明示した `match` はコンパイラが知らせてくれる。`_` でまとめた `match` は人が確かめる。

この検査が一番役に立つのは、後から状態を追加したときです。たとえば、`JobState`に`Cancelled`という状態を足したとします。すると、`Cancelled`を扱っていない`match`が、すべてコンパイルエラーとして列挙されます。つまり、状態を追加したことで修正しなければならない箇所の一覧を、コンパイラが作ってくれるわけです。

ここで、少し実践的な場面も見ておきます。状態を持つ構造体の中で、`&mut self`を受け取るメソッドから、状態を次の状態へ進めたいことがあります。このとき、`self.state`から古い状態を、所有権ごと取り出す必要があるのですが、借りている構造体から値をただ持ち出すことはできません。代わりの値を置いておく必要があるのです。そのために使うのが、`std::mem::replace`という関数です。

<!-- standalone -->
```rust
#[derive(Debug)]
enum JobState {
    Pending,
    Running { lines: Vec<String> },
    Done { count: usize },
}

struct Job {
    state: JobState,
}

impl Job {
    fn feed(&mut self, line: &str) {
        // Running のときだけ、中の Vec に追加する
        if let JobState::Running { lines } = &mut self.state {
            lines.push(line.to_string());
        }
    }

    fn finish(&mut self) {
        // 古い状態を取り出し、代わりに Pending を置く。古い状態の Vec を移動して使える
        let old = std::mem::replace(&mut self.state, JobState::Pending);
        self.state = match old {
            JobState::Running { lines } => JobState::Done { count: lines.len() },
            other => other, // Running 以外は変えない
        };
    }
}

fn main() {
    let mut job = Job { state: JobState::Running { lines: Vec::new() } };
    job.feed("INFO|a");
    job.feed("ERROR|b");
    job.finish();
    if let JobState::Done { count } = job.state {
        println!("完了: {count}件");
    }
}
```

さて、網羅性の検査の話に戻ります。この検査には、一つ抜け穴があります。`_ => ...`という、「その他すべて」を受け止める腕があると、新しく追加した状態は、そこに吸い込まれてしまい、エラーにならないのです。

<!-- standalone -->
```rust
#[derive(Debug)]
enum JobState {
    Pending,
    Running,
    Done { count: usize },
    Cancelled, // 後から追加した状態
}

// すべてを明示：Cancelled を足したとき、ここはエラーになって気付ける
fn label(s: &JobState) -> &'static str {
    match s {
        JobState::Pending => "pending",
        JobState::Running => "running",
        JobState::Done { count: 0 } => "done (empty)", // リテラルのパターンも書ける
        JobState::Done { .. } => "done",
        JobState::Cancelled => "cancelled",
    }
}

// _ でまとめる：Cancelled を足してもエラーにならない。意図どおりかは人が確かめる
fn has_result(s: &JobState) -> bool {
    match s {
        JobState::Done { .. } => true,
        _ => false,
    }
}

fn main() {
    for s in [JobState::Pending, JobState::Running, JobState::Done { count: 1 }, JobState::Cancelled] {
        println!("{s:?}: {} {}", label(&s), has_result(&s));
    }
}
```

ですから、`_`を使ってよいのは、「`Done`かどうか」のように、問いそのものが一部のバリアントだけに関係するときに限ります。状態ごとに振る舞いが変わるような処理では、すべてのバリアントを並べて書くようにします。配布コードでは、`state_label`が前者の例で、`completed_count`が後者の例になっています。

## 6. `Option`：値がないことを型で表す

5章までで、`enum`と`match`の基本を見てきました。実は、第1回から使ってきた`Option`も、この`enum`の一つです。ここで改めて、`Option`を`enum`として見直してみます。

Rustには`null`がありません。値がないかもしれない場所には、`Option<T>`を使います。その定義は、次のようになっています。

```rust
enum Option<T> {
    None,
    Some(T),
}
```

見てのとおり、`Option`も普通の`enum`です。`Option<usize>`を受け取った側は、`None`の場合を扱わない限り、中の`usize`を取り出すことができません。そのため、Javaの`NullPointerException`や、Pythonの`'NoneType' object has no attribute`に当たる誤りは、コンパイルの時点で止まります。

`Option`を使わずに、特別な値で「値がない」ことを表す書き方とは、どう違うのでしょうか。完了した件数を例にして比べてみます。まず図で、区別したい状態を確かめておきます。

![未完了と0件の完了は違う。Pending：completed_count → None。Done { count: 0 }：completed_count → Some(0)。Done { count: 7 }：completed_count → Some(7)](figures/absence-zero.png)

図5：「まだ数えていない」と「数えたら0件だった」は、`None` と `Some(0)` で区別される。

コードで比べると、次のようになります。

<!-- standalone -->
```rust
// 特別な値で表す：-1 は「未完了」。0件の完了と未完了が別の値になるが、型からは分からない
fn count_with_sentinel(done: bool, count: i64) -> i64 {
    if done { count } else { -1 }
}

// Option で表す：未完了は None。0件の完了は Some(0)
fn count_with_option(done: bool, count: usize) -> Option<usize> {
    if done { Some(count) } else { None }
}

fn main() {
    let total: i64 = [count_with_sentinel(true, 0), count_with_sentinel(false, 0)].iter().sum();
    println!("特別な値をうっかり足すと: {total}"); // -1。誤りに気付けない

    let counts = [count_with_option(true, 0), count_with_option(false, 0)];
    // Option<usize> はそのままでは足せない。None をどう扱うかを書く必要がある
    let done_total: usize = counts.iter().flatten().sum();
    let pending = counts.iter().filter(|c| c.is_none()).count();
    println!("完了分の合計: {done_total}, 未完了: {pending}");
}
```

よくある誤解は、`Option`は「`null`に別の名前を付けただけ」だと思い込むことです。両者の違いは、`Option<T>`と`T`とが別の型である、という点にあります。`T`型の変数には`None`が入ることがないので、`Option`でない値については、「もしかしたら値がないかもしれない」と疑う必要がありません。Javaの`Optional<T>`も同じ発想に基づいていますが、Javaでは`Optional`型の変数そのものが`null`になり得る、という違いがあります。

`Option`の値を取り出す方法は、第5回で扱う`Result`とほとんど同じです。`match`、`if let`、`unwrap_or`、`map`、そして`Option`を返す関数の中であれば`?`が使えます。

<!-- standalone -->
```rust
struct Config {
    name: String,
    workers: Option<usize>, // 設定されていないかもしれない
}

// Option を返す関数の中では ? が使える。None なら関数から None を返す
fn first_char_upper(config: &Config) -> Option<char> {
    let c = config.name.chars().next()?;
    Some(c.to_ascii_uppercase())
}

fn main() {
    let configs = [
        Config { name: "batch".into(), workers: Some(4) },
        Config { name: String::new(), workers: None },
    ];
    for c in &configs {
        let workers = c.workers.unwrap_or(1); // なければ既定値 1
        let label = c.workers.map(|n| format!("{n}並列")).unwrap_or_else(|| "既定".to_string());
        println!("{workers} {label} {:?}", first_char_upper(c));
    }
}
```

## 7. パターンの書き方

ここまで、`enum`や`Option`から値を取り出すのに、主に`match`を使ってきました。しかし、いつもすべての場合を書き並べる必要があるわけではありません。一つの形だけを取り出したい場合など、目的に応じて、`match`以外にもパターンで値を取り出す書き方が用意されています。

![パターンの書き方の表（列：書き方・使いどころ）](figures/tables/table-03.png)

表の右の列にある使いどころを、実際のコードで確かめてみましょう。

<!-- standalone -->
```rust
#[derive(Debug)]
enum JobState {
    Pending,
    Done { count: usize },
    Failed { reason: String },
}

fn describe(state: &JobState) -> String {
    // if let：Failed のときだけ取り出す
    if let JobState::Failed { reason } = state {
        return format!("失敗: {reason}");
    }
    // let-else：Done でなければ早く抜ける。以降は count を普通の変数として使える
    let JobState::Done { count } = state else {
        return "未完了".to_string();
    };
    format!("完了: {count}件")
}

fn main() {
    let states = [
        JobState::Pending,
        JobState::Done { count: 0 },
        JobState::Done { count: 4 },
        JobState::Failed { reason: "入力不正".into() },
    ];
    for s in &states {
        println!("{}", describe(s));
    }

    // matches!：ガード（if）付きで、形と条件を同時に見る
    let nonempty = states.iter().filter(|s| matches!(s, JobState::Done { count } if *count > 0)).count();
    println!("1件以上の完了: {nonempty}");

    // let チェーン：if let と条件を && でつなぐ
    if let Some(JobState::Done { count }) = states.get(1)
        && *count == 0
    {
        println!("2番目は0件で完了");
    }
}
```

ここで、参照に対してパターンを当てはめたときの振る舞いにも触れておきます。参照に対してパターンを当てると、中のフィールドは、参照として束縛されます。たとえば、`&JobState`に`JobState::Failed { reason }`というパターンを当てると、`reason`の型は`String`ではなく`&String`になります。これを「既定の束縛モード」と呼びます。借りているだけの値から、パターンで所有権を取り出そうとすると、第3回で学んだ規則に反するので、E0507というエラーになります（[move_from_borrow.rs](../examples/diagnostics/move_from_borrow.rs)）。

ほかの言語と比べておくと、Rubyでも、Ruby 3から`case`/`in`を使ってパターンマッチを書けるようになりました。ただし、網羅性の検査はないので、どの腕にも一致しなかった場合は、実行時に`NoMatchingPatternError`になります。

<!-- compare -->
```ruby
def describe(state)
  case state
  in { status: :done, count: Integer => n } then "完了: #{n}件"
  in { status: :failed, reason: String => r } then "失敗: #{r}"
  in { status: :pending } then "未完了"
  end
end

puts describe({ status: :done, count: 3 })
puts describe({ status: :failed, reason: "入力不正" })
begin
  describe({ status: :running })
rescue NoMatchingPatternError => e
  puts "実行時に検出: #{e.class}"
end
```

## 8. 不正な値を作らせない：スマートコンストラクタ

ここまでで、`enum`を使って状態の組み合わせを制限する方法を見てきました。しかし、それだけでは防げない制約もあります。たとえば、「ポート番号は0以外」「メッセージは空でない」といった、値の範囲や形式についての制約です。これを型で守るには、中身を非公開にした構造体と、値を検査してから作る関連関数とを組み合わせます。この関連関数のことを、スマートコンストラクタと呼びます。

![外部からの入力は、公開された生成関数newだけを通る。newが範囲を検査し、正しければ値を包んだSome、正しくなければNoneを返す。フィールドが非公開なので、検査を通らずに値を作る道はない。](figures/smart-constructor.png)

図6：フィールドを非公開にすると、値を作る入口は生成関数だけになる。検査はそこで一度だけ書けばよい。

コードで書くと、次のようになります。

<!-- standalone -->
```rust
mod config {
    // フィールドが非公開なので、モジュールの外からは Port(..) と直接作れない
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Port(u16);

    impl Port {
        // 作る道はここだけ。範囲の検査をここに集める
        pub fn new(value: u16) -> Option<Port> {
            if value == 0 { None } else { Some(Port(value)) }
        }

        pub fn get(self) -> u16 {
            self.0
        }
    }
}

use config::Port;

// Port を受け取る関数は、0 でないことを検査し直さなくてよい
fn listen(port: Port) -> String {
    format!("listening on {}", port.get())
}

fn main() {
    match Port::new(8080) {
        Some(p) => println!("{}", listen(p)),
        None => println!("不正なポート"),
    }
    println!("{:?}", Port::new(0));
}
```

モジュールの外で`config::Port(0)`のように直接値を作ろうとすると、E0603というエラーになります（[private_field.rs](../examples/diagnostics/private_field.rs)）。Rustの可視性はモジュール単位で決まるので、同じモジュールの中であれば、非公開のフィールドにも触れることができます。モジュールについては、第8回で詳しく扱います。

この書き方の利点は、検査をする場所が一か所に集まることです。`Port`型の値を持っているのであれば、それは必ず検査を通った値だと言えます。Javaでも、コンストラクタで検査をして、`private final`のフィールドを持たせれば、同じことができます。ただ、Rustでは`null`の`Port`というものも存在しないので、値を受け取る側で確かめなければならないことが、さらに減ります。

なお、この例では、検査に失敗したときに`None`を返しています。失敗した理由まで伝えたいのであれば、`Option`ではなく、第5回で学ぶ`Result`を返すようにします。

## 9. 状態の遷移を型にする：型状態パターン

ここまでの`JobState`では、「今どの状態にあるか」を値で表してきました。これをもう一歩進めると、「どの状態からどの状態へ移ってよいか」という遷移のルールまで、型で表すことができます。状態を型引数として持たせ、許される遷移だけをメソッドとして定義する、という書き方です。これを、型状態（typestate）パターンと呼びます。

<!-- standalone -->
```rust
use std::marker::PhantomData;

// 状態を表す空の型
struct Pending;
struct Running;

struct Job<S> {
    name: String,
    lines: usize,
    _state: PhantomData<S>, // 大きさ0。S を型引数として使っている目印
}

impl Job<Pending> {
    fn new(name: &str) -> Self {
        Job { name: name.to_string(), lines: 0, _state: PhantomData }
    }
    // self を値で受け取る：開始すると、Pending の Job はもう使えない
    fn start(self) -> Job<Running> {
        Job { name: self.name, lines: self.lines, _state: PhantomData }
    }
}

impl Job<Running> {
    fn read(mut self, n: usize) -> Self {
        self.lines += n;
        self
    }
    fn finish(self) -> String {
        format!("{}: {} lines", self.name, self.lines)
    }
}

fn main() {
    let report = Job::new("集計").start().read(3).read(2).finish();
    println!("{report}");
    // Job::new("x").finish(); // E0599：Pending の Job に finish はない
    // Job::new("x").read(1);  // E0599：開始前には読めない
}
```

このコードで、まだ開始していない`Job`に対して`finish`を呼ぼうとすると、E0599というエラーになります（[typestate.rs](../examples/diagnostics/typestate.rs)）。普通なら、実行時に「まだ開始していません」というエラーを返すところですが、型状態パターンでは、そもそもそのような呼び出しをコンパイルできなくしているのです。さらに、`start`は`self`を値で受け取るので、開始した後で、古い`Job<Pending>`を使い回すこともできません。

状態の遷移を図にすると、次のようになります。

![Job<Pending>はnewで作られ、startでJob<Running>に変わる。Job<Running>はreadを何度でも呼べ、finishで集計結果のStringを返す。Pendingのままfinishやreadを呼ぶとE0599になる。](figures/typestate-transitions.png)

図7：遷移のメソッドは `self` を値で受け取るので、古い状態の値は残らない。存在しない遷移はコンパイルの段階で拒否される。

型状態は強力な方法ですが、使えない場面もあります。状態が、実行時の入力によって決まる場合です。たとえば、ファイルを読んだ結果によって成功か失敗かが分かれるのであれば、その結果は、コンパイルの時点では分からないので、`enum`で表すしかありません。動作例の[typestate](../examples/demo/src/bin/typestate.rs)では、型状態で組み立てたジョブの最後に、配布コードの`JobState`を返す形にしています。手順の順序は型状態で守り、実行時に決まる結果は`enum`で表す、という組み合わせです。

## 10. 設計の選び方

この回では、状態や値を表すための書き方を、いくつか見てきました。それぞれ、防げる誤りと防げない誤りが違います。ここで、それらを並べて比べてみます。

![設計の選び方の表（列：書き方・防げる誤り・防げない誤り・向いている場面）](figures/tables/table-04.png)

表の一行目、フラグと任意のフィールドで表す書き方は、防げる誤りが何もありません。とりわけ、`bool`のフラグが増えていくと、表せる組み合わせの数は倍々に増えていきます。そのうちで意味のある組み合わせがいくつあるのかを数えてみると、`enum`にすべき理由がはっきりします。

<!-- standalone -->
```rust
// フラグ二つ：4通りの組み合わせのうち、started=false かつ done=true は意味がない
struct FlagJob {
    started: bool,
    done: bool,
}

// enum：意味のある3通りだけ
#[derive(Debug)]
enum Stage {
    NotStarted,
    InProgress,
    Finished,
}

fn to_stage(job: &FlagJob) -> Option<Stage> {
    match (job.started, job.done) {
        (false, false) => Some(Stage::NotStarted),
        (true, false) => Some(Stage::InProgress),
        (true, true) => Some(Stage::Finished),
        (false, true) => None, // 矛盾した組み合わせ。enum では作れない
    }
}

fn main() {
    for (started, done) in [(false, false), (true, false), (true, true), (false, true)] {
        let job = FlagJob { started, done };
        println!("started={started} done={done} -> {:?}", to_stage(&job));
    }
}
```

もっとも、どの書き方を選んだとしても、型では書き表せない制約は残ります。たとえば、「件数は、入力の行数以下である」といった値どうしの関係は、テストで確かめます。型で守ること、テストで確かめること、レビューで見ること、をそれぞれ分けて考える、というのが、この講座全体を通した方針です。

## 11. 配布コードを読む：logsum に `model` を足す

ここからは、この回の演習の話に移ります。第3回で作った`logsum`の`line` moduleでは、ログの一行を、`LineView`という借用の形で切り分けました。今回は、そこに`model` moduleを足します。そして、借用の形の行を、値を所有する型`Record`に変換し、処理全体の進み具合を`RunState`で表します。本文でここまで使ってきた`JobState`は、考え方を示すための例でした。配布コードでは、それを「ログを読み進める処理」に当てはめた`RunState`を使います。

完成例は[solutions/reference/src/model.rs](../solutions/reference/src/model.rs)にあります。その中に出てくる名前と、それぞれの役割を、表にまとめておきます。

![配布コードを読む：logsum に model を足すの表（列：名前・種類・役割・この回の論点）](figures/tables/table-05.png)

表にある`RunState`の遷移は、`accept`・`reject`・`finish`・`fail`の四つのメソッドで行います。どのメソッドも`self`を値で受け取り、新しい状態を返します。9章の型状態パターンで、遷移のメソッドが`self`を値で受け取っていたのと同じ考え方です。

<!-- standalone -->
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
enum RunState {
    Pending,
    Running { accepted: usize, rejected: usize },
    Finished { accepted: usize, rejected: usize },
    Failed { line: usize, reason: String },
}

impl RunState {
    // self を値で受け取るので、呼び出し元の古い状態は使えなくなる。
    // 「古い状態を見ながら新しい状態を書く」取り違えが起きない。
    fn accept(self) -> Self {
        match self {
            Self::Pending => Self::Running { accepted: 1, rejected: 0 },
            Self::Running { accepted, rejected } => Self::Running { accepted: accepted + 1, rejected },
            done => done, // Finished と Failed は変わらない
        }
    }

    fn finish(self) -> Self {
        match self {
            Self::Pending => Self::Finished { accepted: 0, rejected: 0 },
            Self::Running { accepted, rejected } => Self::Finished { accepted, rejected },
            done => done,
        }
    }
}

fn main() {
    let state = RunState::Pending.accept().accept().finish();
    assert_eq!(state, RunState::Finished { accepted: 2, rejected: 0 });
    // 終わった処理に accept しても、状態は変わらない。
    assert_eq!(state.clone().accept(), state);
    let failed = RunState::Failed { line: 3, reason: "壊れた行".into() };
    assert_eq!(failed.clone().finish(), failed);
}
```

このコードの中の`done => done`という腕は、`_`と似ていますが、値を`done`という名前で受け取って、それをそのまま返しています。ここで`_`ではなく`done`と書いているのは、元の値を返すためです。ただし、この書き方にも、5章で注意した`_`の問題がそのまま当てはまります。もし`RunState`に`Cancelled`を追加したら、この腕が、新しい状態も黙って受け取ってしまうのです。それでもここでこう書いているのは、どの遷移関数でも「終わった状態」の扱いは同じだからで、そのために許容しています。一方、`label`のように、状態ごとに答えが違う関数では、すべてのバリアントを明示しています。

それぞれの関数で、よくある誤りも見ておきます。

`Level::from_label`でよくある誤りは、`to_uppercase()`で新しい`String`を作ってから比べることです。これでも動きはしますが、比べるたびにメモリの確保が起きてしまいます。`eq_ignore_ascii_case`を使えば、確保をせずに、大文字と小文字を区別しないで比べられます。

`RunState::accept`でよくある誤りは、`Finished`の状態の後で`accept`が呼ばれたときに、`Running`に戻してしまうことです。事後課題のテスト`finished_state_ignores_later_events`が、この誤りを見つけます。

最後に、`Record::from_view`です。この関数は、第3回の借用の形である`LineView`から、値を所有する`Record`を作ります。文字列の複製が起きるのは、この関数の中だけです。第3回の10章でも見たように、複製する場所を一か所に集めておくと、どこでメモリの確保が起きているのかを追いやすくなります。

動作例は、次のように実行します。

```sh
cargo run --locked --manifest-path lectures/04-types-and-state-modeling/examples/demo/Cargo.toml
cargo run --locked --manifest-path lectures/04-types-and-state-modeling/examples/demo/Cargo.toml --bin typestate
```

動作例には、本文の節に対応する実行プログラムが四つ用意してあります。

![配布コードを読む：logsum に model を足すの表（列：プログラム・対応する節・内容）](figures/tables/table-06.png)

表で参照しているもの：[derives](../examples/demo/src/bin/derives.rs)、[patterns](../examples/demo/src/bin/patterns.rs)、[smart_constructor](../examples/demo/src/bin/smart_constructor.rs)、[typestate](../examples/demo/src/bin/typestate.rs)

## 12. テストは何を確かめているか

演習の目標になるテストも見ておきます。[requirements.rs](../solutions/reference/tests/requirements.rs)の10件は、それぞれ違う誤った実装を見つけるために選んであります。また、第3回の10件のテストは、`tests/lesson03.rs`に回帰テストとして残してあります。これによって、今回の変更で第3回の振る舞いを壊していないことも、同時に確かめられます。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-07.png)

この中で、`level_order_follows_severity`だけは、配布した時点ですでに成功します。3章の表で見たとおり、`#[derive(PartialOrd, Ord)]`は、バリアントを書いた順番に大小を決めるので、`Level`の定義を変えない限り、このテストは成り立つからです。つまり、このテストは「何かを実装すること」のためではなく、「バリアントの並び順を変えたら壊れる」ということを記録しておくために置いてあります。

## 13. 演習・事後課題・設計課題

最後に、この回で取り組む課題をまとめておきます。

授業内の演習の内容は、この回の最後の[演習問題](#演習問題)にあります。`starter`の初期状態では、`cargo check`は成功し、`requirements`のテストは、1件成功・5件失敗・4件保留になります。成功する1件は、12章で見た`level_order_follows_severity`です。失敗のほうは、未実装の`todo!`によるもので、配布したときに意図した状態です。

```sh
cd lectures/04-types-and-state-modeling/exercises/starter
cargo test --locked level_from_label_ignores_case
```

診断の例は四つ用意してあります。各ファイルの先頭のコメントに答えが書いてあるので、予想を書き終えてから開くようにします。四つのファイルがそれぞれ、この回のどの規則に関係しているのかは、次の表のとおりです。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-08.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[move_from_borrow.rs](../examples/diagnostics/move_from_borrow.rs)、[private_field.rs](../examples/diagnostics/private_field.rs)、[typestate.rs](../examples/diagnostics/typestate.rs)

診断は、次のようにまとめて確かめられます。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、終わった状態を扱うテストを通すことと、`RunState`に状態を一つ追加して、コンパイラが示した修正箇所を記録することです。後者は、5章で見た網羅性の検査を、実際に体験してもらうための課題です。詳しくは[事後課題](../assignments/homework.md)にあります。

設計課題は、これまでと少し違い、要求の文章だけを渡す演習です。「`DEBUG`レベルを加え、不正な行が3行を超えたら読み込みを打ち切る」という要求を、`Level`と`RunState`の変更として設計してもらいます。受け入れ条件は、バイナリを外から起動して、その出力と終了コードを確かめるテスト（`exercises/design/acceptance.rs`）として配布します。関数のシグネチャ、型、自分で書くテストは、すべて自分で決めます。手順と評価の観点は、[設計課題の説明](#設計課題)にあります。

## 14. まとめと次回

この回で学んだことを、次の三つにまとめて振り返っておきます。

- 状態ごとに必要なデータが違うなら、データを持つ `enum` で表す。矛盾した組み合わせは作れなくなる。
- 値の不在は `Option` で表す。0や-1のような特別な値は、正常な値と区別できなくなる。
- `match` はすべてのバリアントを明示すると、状態を追加したときにコンパイラが修正箇所を列挙してくれる。`_` は問いが一部のバリアントだけに関するときに使う。

一方で、今回は扱わなかったこともあります。ジェネリックな`enum`の定義、`#[non_exhaustive]`属性、`Box`を使った再帰的な`enum`（木構造など）は、発展的な内容なので、この講座では扱いません。

次回は、エラー処理を学びます。今回の`Level::from_label`や`Record::from_view`は、読めない行を`None`で表していました。しかし、`None`からは、「区切りがなかった」のか、「知らないレベルだった」のか、その理由が分かりません。次回学ぶ`Result`は、「失敗したかもしれない、そしてその理由はこれだ」ということを表せる型です。あわせて、`RunState::Failed { reason: String }`の`reason`を、ただの文字列ではなく型で表すと、何がよくなるのかも考えます。

## 一次資料

- [The Rust Programming Language 5. Using Structs to Structure Related Data](https://doc.rust-lang.org/book/ch05-00-structs.html)：`struct`、メソッド、関連関数。
- [The Rust Programming Language 6. Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)：`enum`、`Option`、`match`、`if let`、`let-else`。
- [The Rust Programming Language 19. Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html)：パターンの全構文。
- [The Rust Reference: Patterns](https://doc.rust-lang.org/reference/patterns.html)：束縛モードと網羅性の正式な定義。
- [std::option](https://doc.rust-lang.org/std/option/index.html)：`Option` のメソッド一覧。
- [Rust API Guidelines: Type safety](https://rust-lang.github.io/api-guidelines/type-safety.html)：newtype と、意味のある型を使う指針。

## 演習問題

`logsum` に `model` module を足す。第3回の借用 `LineView` を所有する `Record` に変換し、処理の進み具合を `RunState` で表す。

### 実装の契約

`src/line.rs` は第3回の完成例と同じ。自分の第3回の解答を使ってもよい。今回の対象は `src/model.rs` で、`Level::label` と型の定義は配布済み、七つの関数が `todo!` になっている。

#### from_label

`Level::from_label` は大文字小文字を区別せずに表記を比べ、知らない表記には `None` を返す。比較のために新しい `String` を作らない（`eq_ignore_ascii_case`）。

#### from_view

`Record::from_view` は `LineView` のレベルを `Level` に変換し、メッセージだけを `to_string` で複製する。レベルが不明なら `None`。

#### accept

`RunState::accept` と `reject` は `self` を値で受け取り、件数を一つ増やした新しい状態を返す。`Pending` からは `Running` になる。`Finished` と `Failed` は変えない。

#### finish

`RunState::finish` は `Running` の件数をそのまま `Finished` に移す。`Pending` のまま終えたら0件の完了とする。`fail` は未完了の状態だけを `Failed` にする。

#### read_records

`content_lines`・`split_line`・`Record::from_view` を順につなぎ、受け付けた行を `Vec<Record>` に集めながら `RunState` を更新する。最後に `finish` する。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は1件成功・5件失敗・4件保留（成功する1件は `level_order_follows_severity`）。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 設計課題

`logsum` に二つの要求が加わった。一つは `DEBUG` レベルを受け付けること、もう一つは不正な行が多すぎる入力を途中で打ち切ることである。この変更を、`Level` と `RunState` の型の変更として設計する。

#### 要求

- 引数なしで起動したら、標準入力からログを読む（今の固定の `SAMPLE` の代わり）。
- `DEBUG` を新しいレベルとして受け付ける。重要度は `DEBUG < INFO < WARN < ERROR` の順。表記の大文字小文字は区別しない。
- 受け付けた行は、今と同じく `LEVEL: message` の形で一行ずつ標準出力に書く。
- 不正な行（区切りがない、レベルが不明）は3行までは読み飛ばして続ける。4行目の不正な行に出会ったら、その時点で読み込みを打ち切る。コメント行と空行は不正な行に数えない。
- 最後の行に状態を書く。正常に終わったら `状態: 完了（受理N件・拒否M件）`、打ち切ったら `状態: 中断（K行目で拒否が3件を超えました）`。`K` は入力の物理行の番号（1始まり、コメントと空行も数える）。
- 終了コードは、完了なら0、中断なら1。

打ち切りを `RunState` のどの variant で表すか（`Failed` を使うか、新しい variant を足すか）、上限の「3」をどこに持たせるか（定数、`RunState` のフィールド、遷移の関数の引数）、行番号をどこで数えるかは自分で決める。

#### 受け入れ条件

[design/acceptance.rs](../exercises/design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストはバイナリを起動して標準入力にログを渡し、標準出力と終了コードだけを確かめる。

```sh
cd lectures/04-types-and-state-modeling/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

![受け入れ条件の表（列：テスト・確かめる振る舞い）](figures/tables/table-09.png)

`DEBUG` を受け付けると、配布済みの `requirements.rs` のうち `DEBUG` を不明なレベルとして扱っていたテストが失敗する。要求が変わったのでテストも直す。どのテストをどう直したか、なぜ直してよいと判断したかを設計メモに書く。

加えて、自分で決めた型と関数に対する単体テストを三つ以上書く。そのうち一つは、中断した後の状態に `accept` や `reject` を呼んでも状態が変わらないことを確かめるものにする。

#### 提出物

- 実装と、受け入れテスト5件・直した既存テスト・自作テストの実行結果。
- 設計メモ（A4一枚程度）：打ち切りの表し方を二案以上比べ、選んだ理由。`DEBUG` を足したときにコンパイラが示した修正箇所（E0004 の一覧）と、その直し方。

#### 評価の観点

![評価の観点の表（列：観点・配点・基準）](figures/tables/table-10.png)

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
