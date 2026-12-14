# 第7回 講義テキスト：コレクション・イテレータ・クロージャ

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改稿: 2026-12-14 / 120分 / Rust edition 2024

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

ログの集計は、「列を読み、条件で絞り、種類ごとに数える」という変換の組み合わせです。Pythonならリスト内包表記と `collections.Counter`、Rubyなら `select` と `tally`、JavaならStream APIで書くでしょう。Rustにも同じ道具がそろっています。今回の問いは「データの変換を、所有権と処理コストを意識して組み立てられるか」です。

Rustのイテレータで新しく意識するのは、要素を「借りて読む」「借りて書き換える」「所有して取り出す」のどれで流すかです。Pythonの `for x in items` では、`x` は常に同じオブジェクトへの参照でした。Rustでは `iter()`・`iter_mut()`・`into_iter()` の三つを使い分け、その違いが型に現れます。

もう一つはクロージャです。クロージャが外の変数を読むのか、書き換えるのか、持って行くのかによって、`Fn`・`FnMut`・`FnOnce` という三つの trait のどれを実装するかが決まります。第6回で学んだ trait 境界が、ここでそのまま使われます。

この本文は、授業中の参照と授業後の自習を兼ねています。各節のコード例は単独でコンパイルして実行できます。

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 第6回の確認：trait 境界と `impl Trait` |
| 15〜40分 | `Vec` と要素の所有、`iter`・`iter_mut`・`into_iter` |
| 40〜65分 | 遅延評価、アダプタ、クロージャと `Fn`・`FnMut`・`FnOnce` |
| 65〜105分 | 演習：抽出・変換・グループ別集計 |
| 105〜120分 | `HashMap` と `BTreeMap`、ループとイテレータの選択、不要な複製 |

この回を終えると、次のことができるようになります。

- `iter()`・`iter_mut()`・`into_iter()` の違いを、流れる要素の型で説明できる。
- アダプタが遅延評価であることを踏まえて、抽出・変換・集計を組み立てられる。
- クロージャの捕捉の仕方と `Fn`・`FnMut`・`FnOnce` の関係を説明し、関数の引数に適切な境界を書ける。
- `HashMap`・`BTreeMap`・`HashSet` を目的に応じて選べる。
- ループとイテレータを、読みやすさと所有権の扱いで選び分けられる。

## 1. `Vec` は要素を所有する

`Vec<T>` は、`T` 型の値を連続したメモリに並べて所有する型です。`push` した値は `Vec` に移動し、`Vec` が落ちると要素もすべて落ちます。

<!-- standalone -->
```rust
fn main() {
    let mut lines: Vec<String> = Vec::new();
    let first = String::from("INFO|起動");
    lines.push(first); // first の所有権は lines へ移る
    lines.push("WARN|注意".to_string());

    // 添字で読むと &String。範囲外ならパニック
    let head: &String = &lines[0];
    println!("{head}");

    // get は Option<&String>。範囲外でもパニックしない
    match lines.get(5) {
        Some(line) => println!("{line}"),
        None => println!("6行目はない"),
    }

    // 要素を Vec から取り出すには、remove や pop で所有権ごと抜く
    let last: Option<String> = lines.pop();
    println!("{last:?} / 残り {}", lines.len());
}
```

`let x = lines[0];` とは書けません。`String` は `Copy` ではないので、添字の位置から所有権を移動すると `Vec` に穴が空いてしまうからです（E0507）。読むなら `&lines[0]`、取り出すなら `remove`・`pop`・`swap_remove`、複製するなら `lines[0].clone()` と、意図をコードに書きます。

`Vec` 自身にも、クロージャを受け取ってその場で並べ替えたり削ったりするメソッドがあります。イテレータを使わずに済む場面では、こちらが簡潔です。

<!-- standalone -->
```rust
fn main() {
    let mut lines = vec!["WARN|b", "INFO|a", "ERROR|c", "INFO|a", "DEBUG|x"];

    lines.retain(|l| !l.starts_with("DEBUG")); // 条件を満たす要素だけ残す
    lines.sort(); // 辞書順に並べる（安定ソート）
    lines.dedup(); // 隣り合う重複を一つにする
    println!("{lines:?}");

    // キーを取り出すクロージャで並べる。ここではメッセージ部分で並べる
    lines.sort_by_key(|l| l.split_once('|').map(|(_, m)| m));
    println!("{lines:?}");
}
```

## 2. `iter`・`iter_mut`・`into_iter`

コレクションの要素を順に流す方法は三つあり、流れる要素の型が違います。

![同じ列でも、取り出す値が違う。iter()：&Record：読む。元の列は残る。iter_mut()：&mut Record：要素を変更する。into_iter() on Vec：Record：所有値を消費して取り出す](figures/iteration-modes.png)

図1：同じ `Vec<Record>` から、三つのメソッドで別の型の要素が流れる。

| メソッド | 流れる要素 | 元のコレクション | `for` での書き方 |
| --- | --- | --- | --- |
| `iter()` | `&T` | そのまま残る | `for x in &v` |
| `iter_mut()` | `&mut T` | 中身が変わりうる | `for x in &mut v` |
| `into_iter()` | `T` | 消費されて使えなくなる | `for x in v` |

<!-- standalone -->
```rust
fn main() {
    let mut levels = vec![String::from("info"), String::from("warn")];

    // &T：読むだけ
    for level in &levels {
        print!("{level} ");
    }
    println!();

    // &mut T：その場で書き換える
    for level in &mut levels {
        level.make_ascii_uppercase();
    }

    // T：所有権ごと取り出す。levels はこの後使えない
    let mut owned: Vec<String> = Vec::new();
    for level in levels {
        owned.push(level + "!");
    }
    println!("{owned:?}");
}
```

`for x in v` は `v.into_iter()` の省略形です。`Vec` に対する `into_iter` は `Vec` を消費するので、ループの後で `v` を使うと E0382 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。`&v` に対する `into_iter` は `v.iter()` と同じ意味なので、`for x in &v` なら `v` は残ります。

よくある誤解は、`into_iter()` は常に所有権を取ると思い込むことです。`into_iter` は「その値を消費してイテレータにする」メソッドで、何が流れるかは受け取る側の型で決まります。`Vec<T>` を消費すれば `T`、`&Vec<T>` を消費すれば `&T` が流れます。`&Vec<T>` を消費しても、消えるのは参照だけで、`Vec` は残ります。

## 3. アダプタは遅延評価

`map` や `filter` のように、イテレータを受け取って別のイテレータを返すメソッドをアダプタと呼びます。アダプタは呼んだ時点では何もしません。処理の予定を組み立てるだけで、`collect`・`sum`・`count`・`for` のような「消費する」操作を行ったときに、初めて要素が一つずつ流れます。

<!-- standalone -->
```rust
fn main() {
    let lines = ["INFO|起動", "ERROR|接続", "WARN|注意", "ERROR|再試行"];

    let pipeline = lines
        .iter()
        .inspect(|l| println!("  読む: {l}")) // 要素が流れたら表示する
        .filter(|l| l.starts_with("ERROR"));
    println!("ここまでで読まれた行はない");

    // find は最初に見つかった時点で止まる。3行目以降は読まれない
    let first = pipeline.clone().find(|_| true);
    println!("first = {first:?}");

    // count は最後まで流す
    println!("errors = {}", pipeline.count());
}
```

![抽出と集計で、何を保持するか。入力 &[Record]：元の所有者から借りる。select / filter：Vec<&Record>または遅延した流れ。count / fold：レベル別の件数を保持する](figures/pipeline.png)

図2：アダプタの段では要素を一つずつ流すだけで、何も溜めない。結果を保持するのは最後の `collect` や `fold`。

遅延評価には二つの利点があります。一つは、途中に `Vec` を作らないことです。`filter` の結果を一度 `Vec` に集めてから `map` する、ということをしないので、要素数が多くても中間のメモリを使いません。もう一つは、必要な分だけ処理することです。`find` や `take(3)` は、条件を満たした時点で止まります。

Pythonのジェネレータ式も同じ遅延評価で、リスト内包表記は即時評価です。

<!-- compare -->
```python
lines = ["INFO|起動", "ERROR|接続", "WARN|注意", "ERROR|再試行"]


def read(line: str) -> str:
    print("  読む:", line)
    return line


eager = [read(l) for l in lines if l.startswith("ERROR")]  # 全行を今すぐ読む
print("内包表記:", len(eager))

lazy = (read(l) for l in lines if l.startswith("ERROR"))  # まだ読まない
print("ジェネレータ式を作った")
print("最初:", next(lazy))  # 必要になった分だけ読む
```

Rustでアダプタを呼んだまま使わないと、「`Map` は消費されないと何もしない」という `unused_must_use` の警告が出ます。`v.iter().map(|x| println!("{x}"));` と書いても何も表示されない、という誤りをコンパイラが見つけます。副作用だけが目的なら `for` か `for_each` を使います。

## 4. よく使うアダプタと消費メソッド

イテレータのメソッドは数十ありますが、ログの処理で使うものは限られています。

| 種類 | メソッド | 働き |
| --- | --- | --- |
| 選ぶ | `filter`、`take`、`skip`、`take_while` | 条件や位置で要素を選ぶ |
| 変える | `map`、`filter_map`、`flat_map` | 要素を別の値に変える。`filter_map` は `None` を捨てる |
| 位置 | `enumerate`、`zip`、`rev`、`windows`（スライス） | 番号を付ける、二つの列を組にする |
| 調べる | `any`、`all`、`find`、`position` | 条件を満たすものがあるか。見つかれば止まる |
| 集計 | `count`、`sum`、`max_by_key`、`min_by_key` | 一つの値にまとめる |
| 畳み込む | `fold` | 途中の値を持ち回して一つにまとめる |
| 集める | `collect`、`partition` | コレクションに集める |

<!-- standalone -->
```rust
fn main() {
    let lines = ["INFO|起動", "ERROR|接続", "BAD", "WARN|注意", "ERROR|再試行"];

    // filter_map：解析できた行だけを (重要度, メッセージ) にする
    let parsed: Vec<(&str, &str)> = lines.iter().filter_map(|l| l.split_once('|')).collect();
    println!("{parsed:?}");

    // any / all：見つかった時点で止まる
    println!("ERRORあり: {}", parsed.iter().any(|(lv, _)| *lv == "ERROR"));

    // enumerate + filter + map：ERROR の行番号（1始まり）
    let error_lines: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.starts_with("ERROR"))
        .map(|(i, _)| i + 1)
        .collect();
    println!("ERROR行: {error_lines:?}");

    // max_by_key：最も長いメッセージ
    let longest = parsed.iter().max_by_key(|(_, msg)| msg.chars().count());
    println!("最長: {longest:?}");
}
```

## 5. クロージャは環境を捕まえる

クロージャは、定義した場所の変数（環境）を本体の中で使える無名関数です。どう捕まえるかは、本体での使い方からコンパイラが決めます。

| 本体での使い方 | 捕まえ方 | 捕まえている間、元の変数は |
| --- | --- | --- |
| 読むだけ | 共有参照 `&x` | 読める |
| 書き換える | 可変参照 `&mut x` | 触れない |
| 所有権を手放す（返す、`drop` する） | 値として移動 | 使えない |

<!-- standalone -->
```rust
fn main() {
    let minimum = 2; // 読むだけ → &minimum で捕まえる
    let is_long = |s: &str| s.len() > minimum;
    println!("{}", is_long("abc"));
    println!("minimum はまだ読める: {minimum}");

    let mut seen = 0; // 書き換える → &mut seen で捕まえる
    let mut mark = || seen += 1; // クロージャ自身も mut が要る
    mark();
    mark();
    // mark が最後に使われた後なので、seen を直接読める
    println!("seen = {seen}");

    let report = String::from("done"); // 手放す → 移動して捕まえる
    let finish = || report; // 本体が report を返す
    println!("{}", finish());
    // println!("{report}"); // E0382：report はクロージャへ移動済み
}
```

`move` を付けると、使い方にかかわらず、捕まえる変数をすべて値として移動します。第9回の `thread::spawn` のように、クロージャが元の関数より長く生きる場合に必要です。`Copy` な値（整数など）は、移動ではなく複製されます。

## 6. `Fn`・`FnMut`・`FnOnce`

クロージャを引数に取る関数は、どの種類のクロージャを受け付けるかを trait 境界で書きます。

| trait | 呼び出し側から見た約束 | 受け付けるクロージャ |
| --- | --- | --- |
| `Fn` | 何度でも、同時に呼んでもよい | 読むだけのもの |
| `FnMut` | 何度でも呼べるが、呼ぶたびに中の状態が変わる | 読む、書き換えるもの |
| `FnOnce` | 一回だけ呼ぶ | すべてのクロージャ |

下の行ほど受け付ける範囲が広く、関数の側の制約は強くなります。`FnOnce` を受け取った関数は、それを一回しか呼べません。

<!-- standalone -->
```rust
// 何度でも呼ぶ。中で状態を変えないクロージャだけを受け付ける
fn count_if<F: Fn(&str) -> bool>(lines: &[&str], pred: F) -> usize {
    lines.iter().filter(|l| pred(l)).count()
}

// 何度でも呼ぶが、呼ぶたびに状態が変わってよい。引数に mut が要る
fn visit<F: FnMut(&str)>(lines: &[&str], mut f: F) {
    for line in lines {
        f(line);
    }
}

// 一回だけ呼ぶ。値を手放すクロージャも受け付ける
fn finish<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    let lines = ["INFO|a", "ERROR|b", "ERROR|c"];
    let prefix = "ERROR";
    println!("{}", count_if(&lines, |l| l.starts_with(prefix)));

    let mut total = 0;
    visit(&lines, |l| total += l.len());
    println!("total bytes = {total}");

    let summary = format!("{} lines", lines.len());
    println!("{}", finish(move || summary));
}
```

`Fn` を要求する関数に、変数を書き換えるクロージャを渡すと E0594 になります（[fn_mut_as_fn.rs](../examples/diagnostics/fn_mut_as_fn.rs)）。`FnMut` を要求する関数に、値を手放すクロージャを渡すと E0525 になります（[fn_once_as_fn_mut.rs](../examples/diagnostics/fn_once_as_fn_mut.rs)）。

自分で関数を書くときの選び方は、「呼ぶ側が許せる最も広い境界」を選ぶことです。一回しか呼ばないなら `FnOnce`、繰り返し呼ぶが並行には呼ばないなら `FnMut`、と決めると、利用者が渡せるクロージャが増えます。標準ライブラリの `Option::map` が `FnOnce` を、`Iterator::map` が `FnMut` を取るのはこのためです。

クロージャを返す関数は、第6回の `impl Trait` を使います。クロージャの型には名前がないので、`impl Fn(..) -> ..` と書くしかありません。分岐ごとに別のクロージャを返すなら `Box<dyn Fn>` にします。

<!-- standalone -->
```rust
// 閾値を捕まえたクロージャを返す。move で threshold を所有させる
fn longer_than(threshold: usize) -> impl Fn(&str) -> bool {
    move |s| s.chars().count() > threshold
}

// 分岐ごとに違うクロージャを返すので、型を一つにするため Box<dyn Fn> にする
fn matcher(level: &str) -> Box<dyn Fn(&str) -> bool> {
    match level {
        "any" => Box::new(|_| true),
        other => {
            let prefix = format!("{other}|");
            Box::new(move |line| line.starts_with(&prefix))
        }
    }
}

fn main() {
    let is_long = longer_than(4);
    let is_error = matcher("ERROR");
    for line in ["ERROR|接続失敗", "INFO|起動", "ERROR|再"] {
        println!("{line}: long={} error={}", is_long(line), is_error(line));
    }
    println!("any: {}", matcher("any")("x"));
}
```

クロージャは構造体のフィールドにも持たせられます。型引数に境界を付けて受け取るのは、関数の引数と同じです。

<!-- standalone -->
```rust
// 条件をクロージャとして持つフィルタ。F は構造体ごとに一つの具体的な型に決まる
struct LineFilter<F: Fn(&str) -> bool> {
    name: &'static str,
    keep: F,
}

impl<F: Fn(&str) -> bool> LineFilter<F> {
    fn apply<'a>(&self, lines: &[&'a str]) -> Vec<&'a str> {
        // フィールドのクロージャを呼ぶときは (self.keep)(..) と括弧で囲む
        lines.iter().copied().filter(|l| (self.keep)(l)).collect()
    }
}

fn main() {
    let lines = ["INFO|a", "ERROR|b", "WARN|c"];
    let errors = LineFilter { name: "errors", keep: |l: &str| l.starts_with("ERROR") };
    println!("{}: {:?}", errors.name, errors.apply(&lines));
}
```

## 7. `collect` は型で集め先を選ぶ

`collect` は、`FromIterator` を実装したどの型にでも集められます。何に集めるかは、変数の型注釈か `collect::<型>()` で指定します。指定がないとコンパイラが決められず、E0283 になります（[collect_unknown.rs](../examples/diagnostics/collect_unknown.rs)）。

<!-- standalone -->
```rust
use std::collections::{BTreeSet, HashMap};

fn main() {
    let lines = ["WARN|disk", "INFO|boot", "WARN|net"];

    let levels: Vec<&str> = lines.iter().map(|l| &l[..4]).collect();
    let unique: BTreeSet<&str> = lines.iter().map(|l| &l[..4]).collect();
    let joined: String = lines.iter().map(|l| l.chars().next().unwrap()).collect();
    // (キー, 値) の組を流せば HashMap に集まる。同じキーは後の値で上書きされる
    let last_by_level: HashMap<&str, &str> = lines.iter().filter_map(|l| l.split_once('|')).collect();

    println!("{levels:?}");
    println!("{unique:?}");
    println!("{joined}");
    println!("WARN の最後: {:?}", last_by_level.get("WARN"));

    // Result を流して Result<Vec<_>, _> に集めると、最初の Err で止まる（第5回）
    let numbers: Result<Vec<u32>, _> = ["1", "2", "x"].iter().map(|s| s.parse::<u32>()).collect();
    println!("{numbers:?}");
}
```

`&l[..4]` はバイト位置で切っています。ここでは全行がASCIIの重要度で始まることが分かっているので使えますが、第3回で見たとおり、日本語を含む位置で切るとパニックします。

## 8. 自分の型を `Iterator` にする

`Iterator` trait は、関連型 `Item` とメソッド `next` を一つ実装すれば、`map` や `filter` を含む残りのメソッドがすべて既定の実装で使えるようになります。

<!-- standalone -->
```rust
// 1, 2, 4, 8, ... と倍々に増え、上限を超えたら終わる
struct Backoff {
    current: u32,
    limit: u32,
}

impl Iterator for Backoff {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.current > self.limit {
            return None; // None を返すと反復が終わる
        }
        let value = self.current;
        self.current *= 2;
        Some(value)
    }
}

fn main() {
    let delays: Vec<u32> = Backoff { current: 1, limit: 20 }.collect();
    println!("{delays:?}"); // [1, 2, 4, 8, 16]

    // next しか書いていないのに、sum や map が使える
    let total: u32 = Backoff { current: 1, limit: 20 }.map(|d| d * 100).sum();
    println!("total = {total} ms");
}
```

Javaでは `Iterator<T>` インターフェースの `hasNext` と `next` の二つを実装します。Rustの `next` は `Option<T>` を返すので、一つのメソッドで「次があるか」と「次の値」を同時に表せます。

関数の戻り値としてイテレータを返すときは、具体的な型を書かずに `impl Iterator<Item = ..>` とします。動作例の [custom_iter](../examples/demo/src/bin/custom_iter.rs) は、ログのテキストから `Record` を一つずつ返す `Records` 型と、それを `filter` した `impl Iterator` を返す関数の例です。

## 9. `HashMap`・`BTreeMap`・`HashSet`

キーから値を引くコレクションは、二種類あります。

| 型 | 探す速さ | 反復の順序 | キーに必要な trait |
| --- | --- | --- | --- |
| `HashMap<K, V>` | 平均で一定時間 | 決まっていない（実行ごとに変わりうる） | `Hash + Eq` |
| `BTreeMap<K, V>` | 要素数の対数 | キーの昇順 | `Ord` |
| `HashSet<T>` / `BTreeSet<T>` | 同上 | 同上 | 同上 |

`HashMap` の反復順は、同じ入力でも実行するたびに変わりえます。ハッシュ関数の種（シード）がプロセスごとにランダムに選ばれるからです。これは、悪意のある入力でハッシュの衝突を起こさせる攻撃への対策です。

![内部の格納順と外への表示順を分ける。HashMap：キーから値を探す。既知のレベル順：Info → Warn → Errorを指定。利用者への結果：順序が再現できる文字列](figures/stable-output.png)

図3：集計は `HashMap` で行い、表示の順序は別に決める。

表示やテストで順序を固定したいときは、`BTreeMap` に集めるか、表示する順序を配列で決めます。配布コードの `main.rs` は後者で、`[Level::Info, Level::Warn, Level::Error]` の順に `get` しています。

キーごとに値を更新するときは、`entry` を使います。

<!-- standalone -->
```rust
use std::collections::{BTreeMap, HashMap};

fn main() {
    let words = ["disk", "net", "disk", "cpu", "disk", "net"];

    // entry(key) はキーの場所を一度だけ探す。or_insert(0) は無ければ 0 を入れる
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for w in words {
        *counts.entry(w).or_insert(0) += 1;
    }

    // 表示を安定させるため、BTreeMap に移し替える
    let sorted: BTreeMap<&str, usize> = counts.into_iter().collect();
    println!("{sorted:?}");

    // 件数の多い順に並べたいときは Vec にしてから並べる
    let mut ranking: Vec<(&str, usize)> = sorted.into_iter().collect();
    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{ranking:?}");
}
```

順序を保ったまま重複を除くには、`HashSet` の `insert` が「新しく入ったか」を `bool` で返すことを使います。

<!-- standalone -->
```rust
use std::collections::HashSet;

fn main() {
    let topics = ["disk", "net", "disk", "cpu", "net"];
    let mut seen = HashSet::new();
    // filter のクロージャが seen を書き換えるので、このクロージャは FnMut
    let first_seen: Vec<&str> = topics.iter().copied().filter(|t| seen.insert(*t)).collect();
    println!("{first_seen:?}"); // ["disk", "net", "cpu"]
}
```

`if !map.contains_key(k) { map.insert(k, 0); } *map.get_mut(k).unwrap() += 1;` と書くと、キーを三回探します。`entry` なら一回です。Pythonの `dict.setdefault` や `collections.Counter`、Rubyの `Hash.new(0)` や `tally` に相当します。

## 10. ループとイテレータのどちらで書くか

同じ集計は、`for` ループでもイテレータでも書けます。配布コードの `count_loop` と `count_iter` はその例で、テストの `equivalent` が両者の結果が一致することを確かめています。

性能はどちらも同等です。イテレータのアダプタは単相化とインライン化によって、多くの場合手書きのループと同じ機械語になります。選ぶ基準は読みやすさです。

- 変換・絞り込み・集計が一直線につながるなら、イテレータのほうが意図が見える。
- 途中で `break` や `return` をする、複数の変数を同時に更新する、エラーで早く抜ける、といった場合はループのほうが読みやすい。
- `fold` のクロージャが長くなったら、ループに戻す合図。

<!-- standalone -->
```rust
// 最初の ERROR 行の番号を返す。見つからなければ None
fn first_error_loop(lines: &[&str]) -> Option<usize> {
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("ERROR") {
            return Some(i + 1); // 見つけたら関数ごと抜ける
        }
    }
    None
}

// 同じ処理をイテレータで。position も見つけた時点で止まる
fn first_error_iter(lines: &[&str]) -> Option<usize> {
    lines.iter().position(|l| l.starts_with("ERROR")).map(|i| i + 1)
}

fn main() {
    let lines = ["INFO|a", "WARN|b", "ERROR|c", "ERROR|d"];
    assert_eq!(first_error_loop(&lines), first_error_iter(&lines));
    println!("{:?}", first_error_iter(&lines)); // Some(3)
}
```

この程度ならどちらも読みやすく、好みの範囲です。迷ったら、チームのほかのコードに合わせます。

JavaのStream APIとの違いも押さえておきます。Javaの `Stream` は一度しか使えず、`map` の中で検査例外を投げにくい、という制約があります。Rustのイテレータは普通の値で、`clone` できるものは複製でき、`Result` を流して `collect` すれば失敗も扱えます。

<!-- compare -->
```java
import java.util.*;
import java.util.stream.*;

class Main {
    public static void main(String[] args) {
        List<String> lines = List.of("WARN|disk", "INFO|boot", "WARN|net", "ERROR|cpu");
        Map<String, Long> counts = lines.stream()
            .map(l -> l.split("\\|", 2)[0])
            .collect(Collectors.groupingBy(lv -> lv, TreeMap::new, Collectors.counting()));
        System.out.println(counts);

        Stream<String> errors = lines.stream().filter(l -> l.startsWith("ERROR"));
        System.out.println(errors.count());
        try {
            errors.count(); // 同じ Stream を二度使うと実行時に失敗する
        } catch (IllegalStateException e) {
            System.out.println("再利用: " + e.getClass().getSimpleName());
        }
    }
}
```

Rubyの `Enumerable` は即時評価が既定で、`lazy` を付けると遅延評価になります。Rustは逆で、遅延評価が既定です。

<!-- compare -->
```ruby
lines = %w[WARN|disk INFO|boot WARN|net ERROR|cpu]
p lines.map { |l| l.split("|", 2).first }.tally.sort.to_h
p lines.select { |l| l.start_with?("WARN") }.map { |l| l.split("|").last }
p (1..Float::INFINITY).lazy.map { |n| n * n }.select(&:even?).first(3)
```

## 11. 不要な複製を見つける

イテレータの連鎖では、気付かないうちに複製が入ることがあります。

<!-- standalone -->
```rust
#[derive(Debug, Clone)]
struct Record {
    level: u8,
    message: String,
}

fn main() {
    let records = vec![
        Record { level: 2, message: "接続".into() },
        Record { level: 0, message: "起動".into() },
    ];

    // 複製あり：cloned() で Record ごと（中の String も）複製してから選ぶ
    let copied: Vec<Record> = records.iter().cloned().filter(|r| r.level >= 2).collect();

    // 複製なし：参照のまま選ぶ。元の records が生きている間だけ使える
    let borrowed: Vec<&Record> = records.iter().filter(|r| r.level >= 2).collect();

    // 必要な部分だけ借りる：&str を集める
    let messages: Vec<&str> = records.iter().map(|r| r.message.as_str()).collect();

    println!("{copied:?}\n{borrowed:?}\n{messages:?}");
}
```

確かめる観点は三つです。

- `clone()` や `cloned()` は、本当に所有値が必要な場所にだけあるか。結果を元のデータより長く使わないなら、参照の `Vec<&T>` で足りる。
- 途中で `collect` して `Vec` を作り、すぐにまた `iter()` していないか。連鎖をつなげれば中間の `Vec` は要らない。
- 最後に元のデータを使わないなら、`into_iter()` で所有権ごと流せば複製が要らない。`into_messages` はこの形。

配布コードの `select` が `Vec<&Record>` を返すのは、一つ目の観点の答えです。呼び出し元はレコードを読むだけなので、複製せずに参照を返しています。

## 12. 配布コードを読む

完成例は [solutions/reference/src/lib.rs](../solutions/reference/src/lib.rs) にあります。五つの関数は、要素の受け取り方がすべて違います。

| 関数 | 受け取るもの | 流れる要素 | 返すもの |
| --- | --- | --- | --- |
| `select` | `&[Record]` | `&Record` | `Vec<&Record>`（元を借りたまま） |
| `count_loop` | `&[Record]` | `&Record` | `HashMap<Level, usize>` |
| `count_iter` | `&[Record]` | `&Record` | 同上（`fold` 版） |
| `redact` | `&mut [Record]` | `&mut Record` | なし（その場で変更） |
| `into_messages` | `Vec<Record>` | `Record` | `Vec<String>`（中身を移動） |

`select` でよくある誤りは、比較の向きです。`r.level > minimum` と書くと、`minimum` と同じ重要度が落ちます。`include_equal` テストはこれを見つけます。

`redact` でよくある誤りは、新しい `Vec` を作って返そうとすることです。シグネチャが `&mut [Record]` で戻り値がないので、契約は「その場で変更する」です。

`into_messages` でよくある誤りは、`records.iter().map(|r| r.message.clone())` と書くことです。テストは通りますが、所有権を受け取っているのに文字列を複製しています。`into_iter()` なら `r.message` を移動するだけです。

```sh
cargo run --locked --manifest-path lectures/07-collections-and-iterators/examples/demo/Cargo.toml
cargo run --locked --manifest-path lectures/07-collections-and-iterators/examples/demo/Cargo.toml --bin lazy
```

動作例には、本文の節に対応する実行プログラムが四つあります。

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [lazy](../examples/demo/src/bin/lazy.rs) | 3〜4 | 遅延評価の順序、`enumerate`、`windows` |
| [closures](../examples/demo/src/bin/closures.rs) | 5〜6 | `Fn`・`FnMut`・`FnOnce` を受け取る関数 |
| [custom_iter](../examples/demo/src/bin/custom_iter.rs) | 8 | `Iterator` の実装と `impl Iterator` |
| [maps](../examples/demo/src/bin/maps.rs) | 9 | `HashMap` の `entry`、`BTreeMap`、`HashSet` |

## 13. テストは何を確かめているか

[requirements.rs](../solutions/reference/tests/requirements.rs) の10件は、それぞれ異なる誤実装を見つけるために選んであります。

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `threshold` | `Warn` 以上が2件、元は3件のまま | 元の列を消費・変更する | 授業内 |
| `empty_select` | 空の入力で空の結果 | 先頭要素を前提にする | 授業内 |
| `include_equal` | 境界の重要度を含む | `>` と `>=` の取り違え | 授業内 |
| `loop_counts` | ループ版で `Info` が1件 | `entry` の初期値の誤り | 授業内 |
| `equivalent` | ループ版と `fold` 版が一致 | 片方だけ集計がずれる | 授業内 |
| `repeated_level` | 同じ重要度3件で3 | 上書きして1件になる | 授業内 |
| `redact_errors` | `Error` だけ伏せ字 | 全件、または別の重要度を変える | 事後課題 |
| `owned_messages` | 入力順のメッセージ | 順序が変わる | 事後課題 |
| `empty_counts` | 空の入力で空の `HashMap` | 0件のキーを入れる | 事後課題 |
| `empty_transform` | 空の入力で変更・変換ができる | 空のときにパニックする | 事後課題 |

`empty_counts` は、`count_iter(&[])` が空の `HashMap` を返すことを求めています。「全重要度に0を入れておく」設計もありえますが、今回は「出現したものだけを数える」と決めています。表示の側で `unwrap_or(0)` を使っているのはそのためです。

## 14. 演習・事後課題・設計課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。`starter` の初期状態では、`cargo check` は成功し、`cargo test` は0件成功・6件失敗・4件保留になります。失敗は未実装の `todo!` によるもので、配布時に意図した状態です。

```sh
cd lectures/07-collections-and-iterators/exercises/starter
cargo test --locked include_equal
```

診断例は四つあります。各ファイルの先頭コメントに答えがあるので、予測を書いてから開きます。

| ファイル | 規則 |
| --- | --- |
| [rejected.rs](../examples/diagnostics/rejected.rs) | `into_iter` で消費した `Vec` は使えない |
| [fn_mut_as_fn.rs](../examples/diagnostics/fn_mut_as_fn.rs) | `Fn` のクロージャは捕まえた変数を書き換えられない |
| [fn_once_as_fn_mut.rs](../examples/diagnostics/fn_once_as_fn_mut.rs) | 値を手放すクロージャは一回しか呼べない |
| [collect_unknown.rs](../examples/diagnostics/collect_unknown.rs) | `collect` の集め先が決まらない |

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

事後課題は `redact` と `into_messages` の実装、新しい集計条件の追加です。中間のコレクションが必要かどうかを、追加した条件ごとに説明します。詳細は [事後課題](../assignments/homework.md) にあります。

設計課題では、クロージャを受け取る集計関数 `count_by` を設計します。キーを取り出すクロージャを受け取り、キーごとの件数を返す関数です。クロージャの境界（`Fn`・`FnMut`・`FnOnce`）、戻り値の型（`HashMap` か `BTreeMap` か）、キーの型への制約を決めて、理由を書きます。手順は [設計課題の説明](../exercises/README.md#設計課題) にあります。

## 15. まとめと次回

今回の要点は三つです。

- `iter()` は `&T`、`iter_mut()` は `&mut T`、`into_iter()` は（`Vec` に対しては）`T` を流す。読むだけなら借りる、最後に使うなら消費する。
- アダプタは遅延評価で、消費する操作を呼んだときに一要素ずつ流れる。中間の `Vec` は要らない。
- クロージャの捕まえ方が `Fn`・`FnMut`・`FnOnce` を決める。関数の引数には、呼ぶ回数と状態の変化から最も広い境界を選ぶ。

今回扱わなかったものもあります。`DoubleEndedIterator` や `ExactSizeIterator` などの補助 trait、`peekable`・`scan`・`chunk_by`、`VecDeque` や `BinaryHeap` などのコレクションは、標準ライブラリの文書で必要に応じて調べてください。

次回は、ここまでのコードをモジュールとクレートに整理します。今回の `select` や `count_iter` を、どのモジュールに置き、どこまで `pub` にするかを考えます。テスト、ドキュメント、Lint、依存関係の管理も扱います。

## 一次資料

- [The Rust Programming Language 8. Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)：`Vec`、`String`、`HashMap`。
- [The Rust Programming Language 13. Iterators and Closures](https://doc.rust-lang.org/book/ch13-00-functional-features.html)：クロージャの捕捉、`Fn` 系の trait、イテレータ。
- [std::iter](https://doc.rust-lang.org/std/iter/index.html)：`iter`・`iter_mut`・`into_iter` の三つの形と、遅延評価の説明。
- [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)：アダプタと消費メソッドの一覧。
- [std::collections](https://doc.rust-lang.org/std/collections/index.html)：コレクションの選び方の指針。
- [std::collections::hash_map::Entry](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html)：`entry` API。
