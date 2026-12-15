# 第4回 講義テキスト：型によるデータと状態の表現

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第3回の `split_record` は、ログの一行を `Option<(&str, &str)>` という汎用の型で返しました。動きはしますが、二つの `&str` のどちらが重要度でどちらがメッセージかは、型からは分かりません。今回は、データと状態に名前の付いた型を与えます。

今回の問いは「許されない状態を、型によって作りにくくできるか」です。集計ジョブには「未開始」「実行中」「完了」「失敗」の状態があり、完了なら件数を、失敗なら理由を持ちます。これをフラグと任意のフィールドで表すと、「実行中なのに件数を持つ」「失敗なのに理由がない」という矛盾した値が作れてしまいます。Rustの `enum` は状態ごとに別のデータを持てるので、矛盾した値をそもそも作れない型を書けます。

Javaの `enum` はデータを持てますが、すべての値が同じフィールドを持ちます。Java 21のシールドインターフェースとレコードの組み合わせ、Kotlinの `sealed class`、TypeScriptの判別共用体が、Rustの `enum` に近いものです。PythonとRubyには直接対応するものがなく、慣習や型ヒントで表します。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- `struct` でデータをまとめ、`impl` に関連関数とメソッドを定義できる。
- `derive` で何が使えるようになるかを説明できる。
- 状態ごとに必要なデータを持つ `enum` を設計し、`match` で網羅的に扱える。
- 値の不在を、0や-1のような特別な値ではなく `Option` で表せる。
- 不正な値を作らせない設計（スマートコンストラクタ、型状態）の考え方を説明できる。

## 1. フラグと任意のフィールドで状態を表すと

まず、型の工夫をしない書き方を見ます。Pythonで集計ジョブの状態を表すと、次のようになりがちです。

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

四つとも作れてしまい、実行時にも何も起きません。矛盾は、どこかで `job.count` を `None` のまま足し算したときに、別の場所で例外として現れます。

Javaでも、`String status` と `Integer count` のフィールドを持つクラスにすると同じことが起きます。`count` が `null` なのか `0` なのかは、状態を見ないと判断できません。

Rustでの答えは、「状態ごとに持つデータが違う」ことをそのまま型に書くことです。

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

`Running` に件数を持たせる書き方は、構文として存在しません。状態の綴りの誤りもコンパイルエラーになります。矛盾した値は、実行時に検査するのではなく、作れないのです。

## 2. `struct` と `impl`

データをまとめるのは `struct` です。フィールドに名前を付ける形のほか、名前を付けないタプル構造体、フィールドのないユニット構造体があります。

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

メソッドの最初の引数の形（`&self`・`&mut self`・`self`）は、第2回と第3回で学んだ所有権と借用の三つの形そのものです。シグネチャを見れば、そのメソッドが値を読むだけか、変えるか、消費するかが分かります。Javaの `this` やPythonの `self` には、この区別がありません。

構造体の値を作るときは、すべてのフィールドを指定します。フィールドを取り出すときは、パターンで分解できます。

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

`Self` は「この `impl` の対象の型」の別名です。`Record` と書いても同じ意味ですが、型の名前を変えたときに書き換える箇所が減ります。

## 3. `derive`：よく使う trait を自動で実装する

構造体を定義しただけでは、`==` で比べることも、`{:?}` で表示することもできません。`#[derive(...)]` を付けると、よく使う trait の実装をコンパイラが書きます。

![derive：よく使う trait を自動で実装するの表（列：derive・使えるようになるもの・条件）](figures/tables/table-02.png)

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

`Copy` を付けるかどうかは、意味で決めます。`Level` は小さな値で、複製しても困らないので `Copy` にしています。`Record` は `String` を持つので `Copy` にはできず、複製したいときは `.clone()` と書く必要があります。高くつく複製がコードに見える形で残る、というのが `Clone` と `Copy` を分けている理由です。

`f64` を持つ構造体に `Eq` を付けられないのは、`f64` の `NaN` が自分自身と等しくないからです。`PartialEq` は「等しいかを判定できる」、`Eq` は「さらに、どの値も自分自身と等しい」という約束です。第6回では、このような標準 trait を自分で実装する方法を扱います。

## 4. `enum` は状態ごとに違うデータを持てる

第1節の `JobState` のように、Rustの `enum` の各値（バリアント）は、名前付きフィールド、タプル、データなしのいずれの形でもデータを持てます。

![状態ごとに必要なデータを持つ。Pending / Running：完了件数を持たない。Done { count }：0件も正常な完了結果。Failed { reason }：失敗理由のStringを持つ](figures/state-data.png)

図1：`JobState` の四つの状態と、それぞれが持つデータ。

Java 21では、シールドインターフェースとレコードで同じ構造を書けます。`switch` のパターンマッチも、シールドされた型に対しては網羅性を検査します。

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

型が五つに分かれるJavaと違い、Rustでは一つの `enum` の中にすべての状態が並びます。`enum` の値の大きさは、最も大きいバリアントの大きさに、どのバリアントかを示す小さな札（判別子）を足したものです。ヒープへの割り当ても間接参照もありません。

`enum` にもメソッドを定義できます。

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

`|` は「どちらかのパターン」、`{ .. }` は「フィールドは見ない」という意味です。

データを持たない `enum` には、全値の一覧を関連定数として持たせたり、文字列から作る関連関数を付けたりすることがよくあります。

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

`match` は、`enum` のすべてのバリアントを扱うことを要求します。一つでも漏れると E0004 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。

![状態追加で確認したい場所。enumへ状態を追加：新しい選択肢が増える。全状態を明示するmatch：未対応ならコンパイラが指摘。_でまとめるmatch：追加後も意図どおりか人が確認](figures/match-exhaustive.png)

図2：状態を追加したとき、全状態を明示した `match` はコンパイラが知らせてくれる。`_` でまとめた `match` は人が確かめる。

この検査が最も役に立つのは、状態を後から追加したときです。`JobState` に `Cancelled` を足すと、`Cancelled` を扱っていない `match` がすべてコンパイルエラーとして列挙されます。修正すべき箇所の一覧をコンパイラが作ってくれるわけです。

状態を持つ構造体の中で、`&mut self` から状態を次へ進めたいことがあります。`self.state` から古い状態を取り出す（所有権ごと移動する）には、代わりの値を置く必要があります。`std::mem::replace` はそのための関数です。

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

ただし、`_ => ...` という「その他すべて」の腕があると、新しい状態はそこに吸い込まれ、エラーになりません。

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

`_` を使ってよいのは、「`Done` かどうか」のように、問いそのものが一部のバリアントだけに関するときです。状態ごとに振る舞いが変わる処理では、すべてのバリアントを並べます。配布コードの `state_label` は前者、`completed_count` は後者の例です。

## 6. `Option`：値がないことを型で表す

Rustには `null` がありません。値がないかもしれない場所には `Option<T>` を使います。

```rust
enum Option<T> {
    None,
    Some(T),
}
```

`Option` も普通の `enum` です。`Option<usize>` を受け取った側は、`None` の場合を扱わないと中の `usize` を取り出せません。Javaの `NullPointerException` やPythonの `'NoneType' object has no attribute` に当たる誤りは、コンパイル時に止まります。

特別な値で不在を表す書き方との違いを、完了件数で見ます。

![未完了と0件の完了は違う。Pending：completed_count → None。Done { count: 0 }：completed_count → Some(0)。Done { count: 7 }：completed_count → Some(7)](figures/absence-zero.png)

図3：「まだ数えていない」と「数えたら0件だった」は、`None` と `Some(0)` で区別される。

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

よくある誤解は、`Option` は「`null` に名前を付け替えただけ」だと思い込むことです。違いは、`Option<T>` と `T` が別の型であることです。`T` 型の変数には `None` が入らないので、`Option` でない値については「ないかもしれない」と疑う必要がありません。Javaの `Optional<T>` も同じ発想ですが、`Optional` 型の変数自体が `null` になりえます。

`Option` の値の取り出し方は、第5回の `Result` とほぼ同じです。`match`、`if let`、`unwrap_or`、`map`、`?`（`Option` を返す関数の中で）が使えます。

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

`match` 以外にも、パターンで値を取り出す書き方があります。

![パターンの書き方の表（列：書き方・使いどころ）](figures/tables/table-03.png)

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

参照に対してパターンを当てると、中のフィールドは参照として束縛されます。`&JobState` に `JobState::Failed { reason }` を当てると、`reason` は `&String` です。これを「既定の束縛モード」と呼びます。借りているだけの値から所有権を取り出そうとすると、E0507 になります（[move_from_borrow.rs](../examples/diagnostics/move_from_borrow.rs)）。

Rubyでは、Ruby 3から `case`/`in` でパターンマッチが書けます。ただし網羅性の検査はなく、どの腕にも合わなければ実行時に `NoMatchingPatternError` になります。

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

`enum` で状態の組み合わせを制限しても、「ポート番号は0以外」「メッセージは空でない」のような値の範囲の制約は残ります。これを型で守るには、中身を非公開にした構造体と、検査をしてから値を作る関連関数（スマートコンストラクタ）を組み合わせます。

![外部からの入力は、公開された生成関数newだけを通る。newが範囲を検査し、正しければ値を包んだSome、正しくなければNoneを返す。フィールドが非公開なので、検査を通らずに値を作る道はない。](figures/smart-constructor.png)

図4：フィールドを非公開にすると、値を作る入口は生成関数だけになる。検査はそこで一度だけ書けばよい。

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

モジュールの外で `config::Port(0)` と書くと、E0603 になります（[private_field.rs](../examples/diagnostics/private_field.rs)）。Rustの可視性はモジュール単位なので、同じモジュールの中なら非公開のフィールドにも触れます。モジュールについては第8回で詳しく扱います。

この書き方の利点は、検査が一か所に集まることです。`Port` 型の値を持っていれば、それは検査を通った値です。Javaでもコンストラクタで検査して `private final` フィールドを持たせれば同じことができますが、Rustでは `null` の `Port` もないので、受け取る側の確認がさらに減ります。

失敗の理由を伝えたいなら、`Option` ではなく第5回の `Result` を返します。

## 9. 状態の遷移を型にする：型状態パターン

`JobState` は「今どの状態か」を値で表しました。もう一歩進めると、「どの状態からどの状態へ移れるか」も型で表せます。状態を型引数にして、許される遷移だけをメソッドとして定義する書き方を、型状態（typestate）パターンと呼びます。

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

開始前の `Job` で `finish` を呼ぶと、E0599 になります（[typestate.rs](../examples/diagnostics/typestate.rs)）。実行時に「まだ開始していません」というエラーを返す代わりに、そのような呼び出しをコンパイルできなくしています。`start` が `self` を値で受け取るので、開始した後で古い `Job<Pending>` を使い回すこともできません。

型状態は強力ですが、状態が実行時の入力で決まる場合には使えません。ファイルを読んだ結果によって成功か失敗かが分かれるなら、その結果は `enum` で表すしかありません。動作例の [typestate](../examples/demo/src/bin/typestate.rs) は、型状態で組み立てたジョブの最後に、配布コードの `JobState` を返す形にしています。

![Job<Pending>はnewで作られ、startでJob<Running>に変わる。Job<Running>はreadを何度でも呼べ、finishで集計結果のStringを返す。Pendingのままfinishやreadを呼ぶとE0599になる。](figures/typestate-transitions.png)

図5：遷移のメソッドは `self` を値で受け取るので、古い状態の値は残らない。存在しない遷移はコンパイルの段階で拒否される。

## 10. 設計の選び方

ここまでの三つの書き方を並べます。

![設計の選び方の表（列：書き方・防げる誤り・防げない誤り・向いている場面）](figures/tables/table-04.png)

`bool` のフラグが増えると、表せる組み合わせは倍々に増えます。そのうち意味のあるものがいくつかを数えると、`enum` にすべき理由が見えます。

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

どの書き方でも、型に書けない制約は残ります。「件数は入力の行数以下」のような関係は、テストで確かめます。型で守ること、テストで確かめること、レビューで見ることを分けて考えるのが、この講座全体を通した方針です。

## 11. 配布コードを読む：logsum に `model` を足す

第3回で作った `logsum` の `line` module は、一行を `LineView` という借用の形で切り分けました。今回はそこに `model` module を足し、行を所有する型 `Record` に変換して、処理全体の進み具合を `RunState` で表します。本文の `JobState` は考え方を示すための例で、配布コードではそれを「ログを読み進める処理」に当てはめた `RunState` を使います。

完成例は [solutions/reference/src/model.rs](../solutions/reference/src/model.rs) にあります。

![配布コードを読む：logsum に model を足すの表（列：名前・種類・役割・この回の論点）](figures/tables/table-05.png)

`RunState` の遷移は四つのメソッド（`accept`・`reject`・`finish`・`fail`）で、どれも `self` を値で受け取り、新しい状態を返します。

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

`done => done` の腕は `_` と似ていますが、値を名前で受けてそのまま返しています。ここで `_` を使わず `done` と書くのは、元の値を返すためです。一方で、この書き方には第5節の注意がそのまま当てはまります。`RunState` に `Cancelled` を足したとき、この腕が新しい状態も黙って受け取ってしまいます。どの遷移関数でも「終わった状態」の扱いは同じなので、ここでは許容しています。`label` のように状態ごとに答えが違う関数では、すべてのバリアントを明示します。

`Level::from_label` でよくある誤りは、`to_uppercase()` で新しい `String` を作ってから比べることです。動きますが、比較のたびに確保が起きます。`eq_ignore_ascii_case` は確保せずに比べられます。

`RunState::accept` でよくある誤りは、`Finished` のあとに `accept` されたら `Running` に戻してしまうことです。事後課題の `finished_state_ignores_later_events` がこれを見つけます。

`Record::from_view` は、第3回の借用 `LineView` から所有する `Record` を作ります。文字列を複製するのはここだけです。複製する場所を一か所に集めておくと、どこで確保が起きるかを追いやすくなります。

```sh
cargo run --locked --manifest-path lectures/04-types-and-state-modeling/examples/demo/Cargo.toml
cargo run --locked --manifest-path lectures/04-types-and-state-modeling/examples/demo/Cargo.toml --bin typestate
```

動作例には、本文の節に対応する実行プログラムが四つあります。

![配布コードを読む：logsum に model を足すの表（列：プログラム・対応する節・内容）](figures/tables/table-06.png)

表で参照しているもの：[derives](../examples/demo/src/bin/derives.rs)、[patterns](../examples/demo/src/bin/patterns.rs)、[smart_constructor](../examples/demo/src/bin/smart_constructor.rs)、[typestate](../examples/demo/src/bin/typestate.rs)

## 12. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。第3回の10件は `tests/lesson03.rs` に回帰テストとして残してあり、今回の変更で第3回の振る舞いが壊れていないことも同時に確かめます。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-07.png)

`level_order_follows_severity` は、配布時点で成功します。`#[derive(PartialOrd, Ord)]` はバリアントを書いた順に大小を決めるので、`Level` の定義を変えない限り成り立つからです。このテストは「実装すること」ではなく「並び順を変えたら壊れること」を記録するために置いてあります。

## 13. 演習・事後課題・設計課題

授業内の演習は この回の最後の[演習問題](#演習問題)にあります。`starter` の初期状態では、`cargo check` は成功し、`requirements` のテストは1件成功・5件失敗・4件保留になります。成功する1件は前節の `level_order_follows_severity` です。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。

```sh
cd lectures/04-types-and-state-modeling/exercises/starter
cargo test --locked level_from_label_ignores_case
```

診断例は四つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-08.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[move_from_borrow.rs](../examples/diagnostics/move_from_borrow.rs)、[private_field.rs](../examples/diagnostics/private_field.rs)、[typestate.rs](../examples/diagnostics/typestate.rs)

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は、終わった状態を扱うテストを通すことと、`RunState` に状態を一つ追加してコンパイラが示した修正箇所を記録することです。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題は、要求文だけを渡す演習です。`DEBUG` レベルを加え、不正な行が3行を超えたら読み込みを打ち切る、という要求を、`Level` と `RunState` の変更として設計します。受け入れ条件は、バイナリを外から起動して出力と終了コードを確かめるテスト（`exercises/design/acceptance.rs`）として配布します。関数のシグネチャ、型、自分のテストは自分で決めます。手順と評価の観点は [設計課題の説明](#設計課題) にあります。

## 14. まとめと次回

今回の要点は三つです。

- 状態ごとに必要なデータが違うなら、データを持つ `enum` で表す。矛盾した組み合わせは作れなくなる。
- 値の不在は `Option` で表す。0や-1のような特別な値は、正常な値と区別できなくなる。
- `match` はすべてのバリアントを明示すると、状態を追加したときにコンパイラが修正箇所を列挙してくれる。`_` は問いが一部のバリアントだけに関するときに使う。

今回扱わなかったものもあります。ジェネリックな `enum` の定義、`#[non_exhaustive]` 属性、`Box` を使った再帰的な `enum`（木構造）は、発展編の内容です。

次回はエラー処理です。今回の `Level::from_label` や `Record::from_view` は、読めない行を `None` で表しました。`None` からは「区切りがなかった」のか「知らないレベルだった」のかが分かりません。次回の `Result` は「失敗したかもしれない、その理由はこれ」を表します。`RunState::Failed { reason: String }` の `reason` を、文字列ではなく型で表すと何がよくなるかも考えます。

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
