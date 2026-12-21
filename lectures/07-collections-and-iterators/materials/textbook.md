# 第7回 講義テキスト：コレクション・イテレータ・クロージャ

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

前回までに `logsum` は、記録を読み込み、レベル別の件数を数え、結果を表示するところまで育ちました。ところで、ログの集計という仕事をもう少し引いた目で見ると、それは「列を読み、条件で絞り、種類ごとに数える」という変換を何段か組み合わせたものになっています。こうした変換は、Pythonならリスト内包表記と `collections.Counter` で、Rubyなら `select` と `tally` で、JavaならStream APIで書くのが普通でしょう。Rustにも同じ種類の道具がひととおりそろっています。ですから今回の問いは、道具があるかどうかではなく、「データの変換を、所有権と処理コストを意識して組み立てられるか」という点に置かれます。

その意識が具体的にどこに現れるかというと、まずはイテレータです。Rustのイテレータを使うときには、要素を「借りて読む」のか、「借りて書き換える」のか、それとも「所有して取り出す」のか、そのどれで流すかを毎回考えることになります。Pythonで `for x in items` と書いたとき、`x` はいつでも同じオブジェクトへの参照でしたから、こうした区別を意識する場面はほとんどありませんでした。Rustではこれに対応して `iter()`・`iter_mut()`・`into_iter()` という三つのメソッドを使い分け、その違いはループ変数の型としてはっきり現れます。

もう一つの柱がクロージャです。イテレータに「どの行を残すか」「何に変換するか」を伝えるには、小さな関数をその場で書いて渡すのが便利で、その小さな関数がクロージャです。クロージャは外側の変数を使えますが、その変数を読むだけなのか、書き換えるのか、持って行ってしまうのかによって、`Fn`・`FnMut`・`FnOnce` という三つの trait のうちどれを実装するかが決まります。第6回で学んだ trait 境界の考え方が、ここでそのまま使われることになります。

この本文は、授業中に参照するためのものであると同時に、授業後に自分で読み返して復習するためのものでもあります。各節に載せたコード例は、どれも単独でコンパイルして実行できるようにしてあります。

授業はおおよそ次の表の時間配分で進めます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- `iter()`・`iter_mut()`・`into_iter()` の違いを、流れる要素の型で説明できる。
- アダプタが遅延評価であることを踏まえて、抽出・変換・集計を組み立てられる。
- クロージャの捕捉の仕方と `Fn`・`FnMut`・`FnOnce` の関係を説明し、関数の引数に適切な境界を書ける。
- `HashMap`・`BTreeMap`・`HashSet` を目的に応じて選べる。
- ループとイテレータを、読みやすさと所有権の扱いで選び分けられる。

## 1. `Vec` は要素を所有する

イテレータの話に入る前に、流す元になるコレクションのほうを先に見ておきます。ここで最もよく使うのが `Vec<T>` です。`Vec<T>` は、`T` 型の値を連続したメモリに並べ、それらをまとめて所有する型です。「所有する」という点が大事で、`push` した値は `Vec` の中へ移動しますし、`Vec` が落ちるときには中の要素もすべて一緒に落ちます。第2回で見た所有権の規則は、コレクションの中身にもそのまま当てはまるわけです。

次の例では、`Vec` に要素を入れ、添字と `get` で読み、最後に `pop` で取り出しています。読むときと取り出すときとで、得られる型が違うところに注目してください。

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

この例からわかるとおり、`let x = lines[0];` と書くことはできません。`String` は `Copy` ではないので、添字の位置から値を移動しようとすると、`Vec` の中にぽっかり穴が空いてしまうからです。コンパイラはこれを E0507 として拒否します。そのため、要素をどう扱いたいかを、その都度コードに書き分けることになります。読むだけなら `&lines[0]` と参照を取り、取り出したいなら `remove`・`pop`・`swap_remove` で所有権ごと抜き、複製でよいなら `lines[0].clone()` と書きます。どれを選んだかがコードから読み取れるので、後から読む人にも意図が伝わります。

`Vec<String>`が要素をどう持っていて、読む操作と取り出す操作がそれぞれ何をするのかを、図にすると次のようになります。

![lines: Vec<String>は位置・長さ・容量を持ち、ヒープの連続した領域に置いた要素のStringを所有する。添字やgetは要素を借りて読み、popやremoveは所有権ごと取り出す。添字の位置から値を移動しようとすると、Vecに穴が空くのでE0507になる。](figures/vec-owns.png)

図1：`Vec` から読むときは借り、取り出すときは所有権ごと抜く。添字の位置からの移動は許されない。

ところで、`Vec` を加工するたびにイテレータを持ち出す必要があるかというと、そうとは限りません。`Vec` 自身にも、クロージャを受け取ってその場で並べ替えたり削ったりするメソッドが用意されています。元の `Vec` をそのまま変えてしまってよい場面では、こちらのほうが簡潔に書けます。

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

`retain` は条件を満たす要素だけを残し、`sort` は辞書順に並べ、`dedup` は隣り合った重複を一つにまとめます。最後の `sort_by_key` には、並べ替えのキーを取り出すクロージャを渡しています。ここで初めてクロージャが顔を出しましたが、詳しい仕組みは第5節で扱いますので、今のところは「その場で書いた小さな関数」と思っておけば十分です。

## 2. `iter`・`iter_mut`・`into_iter`

`Vec` が要素を所有していることを確かめたところで、次はその要素を順に流す方法に移ります。冒頭で触れたとおり、方法は三つあり、それぞれ流れてくる要素の型が違います。まず全体像を図で見ておきます。

![同じ列でも、取り出す値が違う。iter()：&Record：読む。元の列は残る。iter_mut()：&mut Record：要素を変更する。into_iter() on Vec：Record：所有値を消費して取り出す](figures/iteration-modes.png)

図2：同じ `Vec<Record>` から、三つのメソッドで別の型の要素が流れる。

図2のように、同じ `Vec<Record>` から始めても、`iter()` なら共有参照 `&Record`、`iter_mut()` なら可変参照 `&mut Record`、`into_iter()` なら所有値 `Record` が流れてきます。この三つを、元のコレクションがどうなるか、`for` ではどう書くか、という観点も加えて表にまとめると次のようになります。

![iter・iter_mut・into_iterの表（列：メソッド・流れる要素・元のコレクション・for での書き方）](figures/tables/table-02.png)

表の三行を、実際のコードで順にたどってみます。一つ目のループでは読むだけ、二つ目ではその場で書き換え、三つ目では所有権ごと取り出しています。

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

ここで覚えておきたいのは、`for x in v` という書き方が、実は `v.into_iter()` の省略形だということです。`Vec` に対する `into_iter` は `Vec` そのものを消費するので、ループの後でもう一度 `v` を使おうとすると E0382 になります。この誤りは診断例の [rejected.rs](../examples/diagnostics/rejected.rs) で再現してあります。一方で、`&v` に対する `into_iter` は `v.iter()` と同じ意味になるので、`for x in &v` と書けば、ループの後でも `v` は残っています。上の例で最初のループを `for level in &levels` と書いたのは、このためです。

この点については、よくある誤解があります。それは、`into_iter()` は常に所有権を取ると思い込むことです。`into_iter` は「その値を消費してイテレータにする」メソッドであり、何が流れてくるかは、消費される値の型によって決まります。`Vec<T>` を消費すれば `T` が流れ、`&Vec<T>` を消費すれば `&T` が流れます。後者の場合に消えるのは参照のほうだけで、`Vec` 自体は残っています。名前に引きずられず、「何を消費しているのか」を見るようにすると、この区別は迷わずにつけられます。

## 3. アダプタは遅延評価

要素を流す入口がわかったので、次はその流れの途中に置く加工の段を見ていきます。`map` や `filter` のように、イテレータを受け取って別のイテレータを返すメソッドを、アダプタと呼びます。アダプタについてまず押さえておきたいのは、呼んだ時点では何もしないということです。アダプタは処理の予定を組み立てるだけで、`collect`・`sum`・`count`・`for` のような「消費する」操作が行われたときに、初めて要素が一つずつ流れ始めます。

これは言葉で読むより、実際に動かしてみたほうが納得しやすいので、要素が流れた瞬間に表示する `inspect` を挟んだ例を用意しました。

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

実行すると、「ここまでで読まれた行はない」という表示が、どの「読む:」よりも先に出てきます。つまり、`filter` まで書いた時点では一行も読まれていません。そのあと `find` を呼ぶと、最初の ERROR 行が見つかった時点で止まるので、3行目以降は読まれません。最後の `count` は数え終わるまで止まれないので、今度はすべての行が流れます。

この「流れているだけで溜めない」という性質を、抽出から集計までの全体で描いたのが次の図です。

![抽出と集計で、何を保持するか。入力のスライス：元の所有者から借りる。select / filter：Vec<&Record>または遅延した流れ。count / fold：レベル別の件数を保持する](figures/pipeline.png)

図3：アダプタの段では要素を一つずつ流すだけで、何も溜めない。結果を保持するのは最後の `collect` や `fold`。

図3が示すように、アダプタの段では要素を一つ受け取って次へ渡すだけで、どこにも溜めていません。結果としてデータを保持するのは、最後に置いた `collect` や `fold` だけです。

この遅延評価には、二つの利点があります。一つは、途中に `Vec` を作らずに済むことです。`filter` の結果をいったん `Vec` に集めてから `map` する、という手順を踏まないので、要素の数が多くても中間のメモリを使いません。もう一つは、必要な分だけ処理すれば済むことです。先ほどの `find` や、先頭から三件だけ取る `take(3)` は、条件を満たした時点でそれ以上の要素を読みません。

Pythonに慣れている人は、この振る舞いをジェネレータ式と重ねて理解するとよいでしょう。Pythonでも、リスト内包表記は即時評価で、ジェネレータ式は遅延評価です。同じ入力で両者を比べると、違いがはっきりします。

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

内包表記のほうは、作った瞬間に条件に合う行をすべて読みますが、ジェネレータ式のほうは `next` を呼ぶまで何も読みません。Rustのアダプタは、後者と同じ考え方で動いています。

遅延評価であることには、裏返しの注意点もあります。アダプタを呼んだまま消費しないでおくと、何も起こらないのです。たとえば `v.iter().map(|x| println!("{x}"));` と書いても、何一つ表示されません。ただ、この誤りはコンパイラが見つけてくれて、「`Map` は消費されないと何もしない」という `unused_must_use` の警告が出ます。副作用だけが目的であれば、`map` ではなく `for` か `for_each` を使うのが正しい書き方です。

## 4. よく使うアダプタと消費メソッド

遅延評価の仕組みがわかったところで、実際にどんなアダプタと消費メソッドを使うのかを見ておきます。イテレータのメソッドは数十種類ありますが、すべてを覚える必要はありません。ログの処理でよく使うものは、次の表に挙げたものくらいに限られています。

![よく使うアダプタと消費メソッドの表（列：種類・メソッド・働き）](figures/tables/table-03.png)

表の中から、とくに出番の多いものを組み合わせた例が次のコードです。行を解析して組にし、条件で調べ、行番号を求め、最も長いメッセージを探す、という四つの仕事をしています。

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

最初の `filter_map` は、`split_once` が `Some` を返した行だけを残し、同時に中身を取り出しています。`filter` と `map` を別々に書くより一段短くなり、`BAD` のように区切りのない行は自然に落ちます。続く `any` は、条件を満たす要素が一つ見つかった時点で止まります。三つ目の連鎖では、`enumerate` で番号を付け、`filter` で ERROR 行に絞り、`map` で1始まりの行番号に直しています。最後の `max_by_key` は、キーを取り出すクロージャを渡して最大の要素を探すもので、第1節の `sort_by_key` と同じ形をしています。どの段にもクロージャが渡されていることに気付いたかもしれません。次の節では、そのクロージャのほうに目を向けます。

## 5. クロージャは環境を捕まえる

ここまでの例では、`|l| l.starts_with("ERROR")` のようなクロージャを、特に説明せずに使ってきました。クロージャとは、定義した場所にある変数を本体の中で使える無名関数のことで、その「定義した場所にある変数」をまとめて環境と呼びます。クロージャが環境の変数をどう捕まえるかは、プログラマが指定するのではなく、本体の中でその変数をどう使っているかを見て、コンパイラが決めます。その対応を表にすると次のとおりです。

![クロージャは環境を捕まえるの表（列：本体での使い方・捕まえ方・捕まえている間、元の変数は）](figures/tables/table-04.png)

表の三行に対応する三つのクロージャを、一つのプログラムに並べてみます。読むだけのもの、書き換えるもの、手放すもの、の順です。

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

一つ目の `is_long` は `minimum` を読むだけなので、共有参照で捕まえます。そのため、クロージャを作った後でも `minimum` はそのまま読めます。二つ目の `mark` は `seen` を書き換えるので、可変参照で捕まえます。可変参照を持っている間は元の変数に触れないので、`seen` を直接読むのは `mark` を最後に使った後になります。また、呼ぶたびに中の状態が変わるクロージャなので、`let mut mark` とクロージャの変数自身にも `mut` が必要です。三つ目の `finish` は、本体が `report` をそのまま返す、つまり手放しているので、`report` は値としてクロージャの中へ移動します。移動した後で `report` を使おうとすると、コメントにあるとおり E0382 になります。

使い方から捕まえ方が決まるという規則には、例外の指定も用意されています。クロージャの前に `move` を付けると、本体での使い方にかかわらず、捕まえる変数をすべて値として移動させます。これが必要になるのは、第9回で扱う `thread::spawn` のように、クロージャが元の関数より長く生きる場合です。なお、整数のように `Copy` な値は、`move` を付けても移動ではなく複製になるので、元の変数はそのまま使えます。

## 6. `Fn`・`FnMut`・`FnOnce`

前の節では、クロージャを作る側から捕まえ方を見ました。今度は反対に、クロージャを受け取る側の関数から見てみます。クロージャを引数に取る関数を書くときには、どの種類のクロージャなら受け付けるのかを、trait 境界として書く必要があります。そのために使うのが `Fn`・`FnMut`・`FnOnce` の三つの trait で、前の節で見た三つの捕まえ方とちょうど対応しています。

![環境を共有参照で読むだけのクロージャはFnで、何度でも呼べる。可変参照で変更するクロージャはFnMutで、何度でも呼べるが同時には一つ。所有権を受け取って中で手放すクロージャはFnOnceで、一回だけ呼べる。Fnを実装する型はFnMutとFnOnceも実装する。](figures/closure-capture.png)

図4：捕まえ方が強いほど、呼べる回数の約束は弱くなる。`Fn` を実装するクロージャは `FnMut`・`FnOnce` も実装する。

図4にあるとおり、捕まえ方が強くなるほど、呼べる回数についての約束は弱くなります。環境を読むだけのクロージャは何度でも呼べますが、環境の値を手放すクロージャは一回しか呼べません。そして、`Fn` を実装するクロージャは、`FnMut` と `FnOnce` も実装しています。この関係を、呼び出し側から見た約束と、受け付けるクロージャの範囲で整理したのが次の表です。

![Fn・FnMut・FnOnceの表（列：trait・呼び出し側から見た約束・受け付けるクロージャ）](figures/tables/table-05.png)

表を下の行へ進むほど、受け付けるクロージャの範囲は広がりますが、その代わりに関数の側の制約は強くなります。たとえば `FnOnce` を受け取った関数は、それを一回しか呼べません。三つの境界を使った関数を並べた例で、このことを確かめてみます。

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

`count_if` は述語を要素の数だけ呼ぶので、何度でも呼べて状態を変えない `Fn` を要求しています。`visit` も繰り返し呼びますが、呼ぶたびに `total` が増えてよいので `FnMut` にしてあり、その分、引数の `f` に `mut` が必要になります。`finish` は一回しか呼ばないので `FnOnce` で足り、そのおかげで `summary` を手放す `move` クロージャも受け取れます。

境界と合わないクロージャを渡したときにどうなるかも、診断例で確かめられます。`Fn` を要求する関数に、変数を書き換えるクロージャを渡すと、E0594 になります（[fn_mut_as_fn.rs](../examples/diagnostics/fn_mut_as_fn.rs)）。同じように、`FnMut` を要求する関数に、値を手放すクロージャを渡すと、E0525 になります（[fn_once_as_fn_mut.rs](../examples/diagnostics/fn_once_as_fn_mut.rs)）。

では、自分で関数を書くときにはどの境界を選べばよいのでしょうか。基本の考え方は、「呼ぶ側が許せる最も広い境界」を選ぶことです。一回しか呼ばないのであれば `FnOnce` に、繰り返し呼ぶけれど並行には呼ばないのであれば `FnMut` に、と決めていくと、利用者が渡せるクロージャの種類が増えます。標準ライブラリの `Option::map` が `FnOnce` を取り、`Iterator::map` が `FnMut` を取っているのも、まさにこの考え方によるものです。`Option` の中身は高々一つなのでクロージャは一回しか呼ばれず、イテレータの要素は何個もあるので繰り返し呼ばれる、という違いがそのまま境界に表れています。

ここまではクロージャを受け取る関数を見てきましたが、反対にクロージャを返す関数を書きたくなることもあります。その場合は、第6回で学んだ `impl Trait` を使います。クロージャの型には名前がないので、戻り値の型は `impl Fn(..) -> ..` と書くしかありません。ただし、分岐によって別々のクロージャを返す場合は、それぞれの型が異なるので一つの `impl` にまとめられず、`Box<dyn Fn>` を使って型をそろえます。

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

`longer_than` は引数の `threshold` を捕まえたクロージャを返しています。関数が返った後もクロージャは生き続けるので、`move` で `threshold` を持たせておく必要があります。`matcher` のほうは、`"any"` のときと、それ以外のときとで別のクロージャを返すため、どちらも `Box::new` で包んで `Box<dyn Fn(&str) -> bool>` という一つの型にそろえています。

クロージャを置ける場所は、関数の引数や戻り値だけではありません。構造体のフィールドに持たせることもできます。その場合も、型引数に境界を付けて受け取るという書き方は、関数の引数のときと変わりません。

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

この例では、絞り込みの条件をクロージャとして `LineFilter` に持たせています。フィールドに入れたクロージャを呼ぶときは、`self.keep(l)` ではなく `(self.keep)(l)` と括弧で囲む点に注意が必要です。括弧がないと、`keep` という名前のメソッドを探しにいってしまうからです。

## 7. `collect` は型で集め先を選ぶ

ここまでで、流れの入口であるイテレータと、流れの途中で使うクロージャがそろいました。残るは流れの出口です。これまでの例で何度も使ってきた `collect` は、実は `Vec` 専用ではなく、`FromIterator` を実装した型であれば何にでも集められます。何に集めるかは、変数の型注釈か、`collect::<型>()` という書き方で指定します。どちらの指定もないと、コンパイラは集め先を決められず、E0283 になります（[collect_unknown.rs](../examples/diagnostics/collect_unknown.rs)）。

![一つのイテレータをcollectするとき、型注釈によってVec、HashMap、BTreeSet、String、Result<Vec<T>, E>のどれにでも集められる。Resultに集めると最初のErrで止まる。](figures/collect-targets.png)

図5：`collect` の集め先は型注釈で決まる。`Result<Vec<_>, _>` に集めると、最初の `Err` で止まって返る。

図5に挙げた集め先のうち、いくつかを実際に一つのプログラムで試してみます。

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

同じ `lines.iter().map(..)` から、`Vec<&str>` に集めれば順序どおりの列になり、`BTreeSet<&str>` に集めれば重複のない整列済みの集合になります。文字を流して `String` に集めれば一つの文字列になりますし、`(キー, 値)` の組を流せば `HashMap` になります。`HashMap` の場合、同じキーが二度出てきたときは後の値で上書きされるので、`WARN` には最後の `net` が残ります。最後の `Result<Vec<u32>, _>` は第5回で見た形で、`Result` を流して集めると、最初の `Err` が出た時点で止まり、その `Err` が返ってきます。

なお、この例の `&l[..4]` はバイト位置で文字列を切っています。ここでは、どの行もASCIIの重要度名で始まることがわかっているので問題なく動きます。しかし第3回で見たとおり、日本語を含む位置で同じように切ると、文字の途中を切ることになってパニックします。

## 8. 自分の型を `Iterator` にする

ここまでは標準ライブラリのコレクションから作ったイテレータを使ってきましたが、自分で定義した型をイテレータにすることもできます。そのために必要なものは驚くほど少なく、`Iterator` trait の関連型 `Item` を決め、メソッド `next` を一つ実装するだけです。それだけで、`map` や `filter` を含む残りのメソッドが、すべて既定の実装として使えるようになります。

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

`Backoff` は、待ち時間を1、2、4、8と倍々に増やしていき、上限を超えたら終わるイテレータです。`next` が `None` を返すと、反復はそこで終わります。`main` を見ると、`next` しか書いていないにもかかわらず、`collect` も `map` も `sum` も使えていることがわかります。第6回で学んだ既定のメソッドの仕組みが、ここで大いに役立っているわけです。

`next`を呼ぶたびに`current`がどう変わり、何が返るのかを図で追ってみます。

![Backoffのnextは、currentが1、2、4、8、16のときはその値をSomeで返してcurrentを倍にし、32になって上限20を超えるとNoneを返して反復を終える。collectやmapやsumも、nextだけを使って動く。](figures/backoff-next.png)

図6：`Iterator` を実装する型は `next` だけを書けばよい。`None` を返したところで反復が終わる。

Javaを書いてきた人には、`Iterator<T>` インターフェースで `hasNext` と `next` の二つを実装する形が馴染み深いでしょう。Rustの `next` は `Option<T>` を返すので、「次があるか」と「次の値は何か」を一つのメソッドで同時に表せます。二つのメソッドの呼び出し順に気を配る必要がない分、実装も使い方も単純になります。

自分の型を返す代わりに、関数の戻り値としてイテレータを返したい場合もあります。そのときは、具体的な型の名前を書かずに `impl Iterator<Item = ..>` と書きます。動作例の [custom_iter](../examples/demo/src/bin/custom_iter.rs) には、ログのテキストから `Record` を一つずつ返す `Records` 型と、それに `filter` をかけた `impl Iterator` を返す関数が入っているので、両方の書き方を見比べられます。

## 9. `HashMap`・`BTreeMap`・`HashSet`

ここまでの節では、主に要素を順に並べた列を扱ってきました。しかし、ログの集計で最後に欲しいのは「種類ごとの件数」であり、それにはキーから値を引くコレクションが必要になります。Rustの標準ライブラリには、そうしたコレクションが大きく二種類あります。ハッシュを使う `HashMap` と、キーの順に並べて持つ `BTreeMap` です。キーだけを持つ集合版の `HashSet` も合わせて、違いを表にまとめます。

![HashMap・BTreeMap・HashSetの表（列：型・探す速さ・反復の順序・キーに必要な trait）](figures/tables/table-06.png)

表の中でとくに注意したいのが、反復の順序の列です。`HashMap` を反復したときの順序は、同じ入力であっても、実行するたびに変わりうるのです。これは、ハッシュ関数の種（シード）がプロセスごとにランダムに選ばれるためです。わざわざそうしているのは、悪意のある入力を送ってハッシュの衝突を大量に起こさせる、という攻撃を防ぐためです。

そうなると、件数を数えたあとの表示はどうすればよいか、という問題が出てきます。そこで、集計に使う入れ物と、表示の順序とを分けて考えます。

![内部の格納順と外への表示順を分ける。HashMap：キーから値を探す。既知のレベル順：Info → Warn → Errorを指定。利用者への結果：順序が再現できる文字列](figures/stable-output.png)

図7：集計は `HashMap` で行い、表示の順序は別に決める。

図7のように、集計そのものは `HashMap` で行い、利用者に見せる順序は別のところで決めます。表示やテストで順序を固定したいときの方法は二つあり、`BTreeMap` に集めてキーの順に並べるか、表示する順序を配列で決めておくかです。配布コードの `main.rs` は後者の方法を取っていて、`[Level::Info, Level::Warn, Level::Error]` の順に `get` しています。

次に、件数を数える部分の書き方です。キーごとに値を更新するときは、`entry` を使います。次の例では、単語の出現回数を数え、それを `BTreeMap` に移して表示を安定させ、最後に件数の多い順に並べています。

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

`entry(w)` は、キー `w` の場所を一度だけ探し、`or_insert(0)` はその場所が空なら0を入れて、値への可変参照を返します。その参照の先に `+= 1` しているので、一回の探索で「なければ作って、増やす」という処理が終わります。並べ替えの部分では、件数の降順で比べ、件数が同じときは単語の昇順で比べる、という規則を `then` でつないでいます。

集合のほうにも便利な性質があります。`HashSet` の `insert` は、値が新しく入ったかどうかを `bool` で返します。これを使うと、元の順序を保ったまま重複を除くことができます。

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

ここで `filter` に渡しているクロージャは、呼ばれるたびに `seen` を書き換えています。第6節の分類でいえば `FnMut` で、`Iterator::filter` が `FnMut` を受け付けるからこそ、この書き方ができます。

最後に、`entry` を使わない書き方と比べておきます。`if !map.contains_key(k) { map.insert(k, 0); } *map.get_mut(k).unwrap() += 1;` と書くと、同じ処理のためにキーを三回探すことになります。`entry` を使えば一回で済み、`unwrap` も要りません。他の言語でいえば、Pythonの `dict.setdefault` や `collections.Counter`、Rubyの `Hash.new(0)` や `tally` に相当する道具です。

## 10. ループとイテレータのどちらで書くか

ここまでイテレータの道具を一通り見てきましたが、だからといって何でもイテレータで書けばよい、というわけでもありません。同じ集計は、`for` ループでもイテレータでも書けます。たとえば配布コードの `count_by` を考えてみると、`fold` で `HashMap` を育てていく形にもできますし、外に `HashMap` を置いて `for` で `entry` を更新していく形にもでき、どちらでも同じ結果になります。どちらかに書き換えたときは、同じ入力に対して同じ件数が返ることを確かめるテストを残しておくと安心です。

性能の面では、どちらで書いても同等です。イテレータのアダプタは、単相化とインライン化によって、多くの場合、手書きのループと同じ機械語になります。ですから、選ぶ基準は読みやすさのほうになります。

その読みやすさの判断には、次のような目安があります。

- 変換・絞り込み・集計が一直線につながる処理なら、イテレータで書いたほうが、何をしたいのかという意図がよく見える。
- 途中で `break` や `return` をしたい、複数の変数を同時に更新したい、エラーが起きたら早めに抜けたい、といった場合は、ループで書いたほうが流れを追いやすい。
- `fold` に渡したクロージャが長くなってきたら、ループに戻したほうがよいという合図。

実際に、同じ処理を両方の書き方で並べてみます。最初の ERROR 行の番号を返す関数です。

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

ループ版は、見つけたらその場で `return` して関数ごと抜けます。イテレータ版の `position` も、見つけた時点で止まるので、処理の量は変わりません。この程度の短さであれば、どちらも十分に読みやすく、好みの範囲といってよいでしょう。迷ったときは、同じチームのほかのコードに合わせておくのが無難です。

他の言語から来た人のために、他言語の仕組みとの違いも押さえておきます。まずJavaのStream APIです。Javaの `Stream` には、一度しか使えないことと、`map` の中から検査例外を投げにくいことという制約があります。Rustのイテレータは普通の値なので、`clone` できるものは複製して何度でも使えますし、`Result` を流して `collect` すれば失敗も型として扱えます。次のJavaの例では、同じ `Stream` を二度使おうとして実行時に失敗しています。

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

Rustでは、第3節の例で `pipeline.clone()` としてから `find` を呼び、その後で元の `pipeline` を `count` しました。Javaのこの例とちょうど対照的な使い方になっています。

次にRubyです。Rubyの `Enumerable` は即時評価が既定で、`lazy` を付けると遅延評価になります。Rustはその逆で、遅延評価のほうが既定です。

<!-- compare -->
```ruby
lines = %w[WARN|disk INFO|boot WARN|net ERROR|cpu]
p lines.map { |l| l.split("|", 2).first }.tally.sort.to_h
p lines.select { |l| l.start_with?("WARN") }.map { |l| l.split("|").last }
p (1..Float::INFINITY).lazy.map { |n| n * n }.select(&:even?).first(3)
```

最後の行は、無限の範囲から偶数の平方を三つ取り出しています。Rubyでは `lazy` を付けてはじめてこれが可能になりますが、Rustのイテレータでは何も付けずに同じことができます。

## 11. 不要な複製を見つける

ループとイテレータの使い分けがわかったところで、イテレータを使うときに起こりやすい落とし穴を一つ見ておきます。イテレータの連鎖では、気付かないうちに複製が入り込んでいることがあるのです。次の例では、同じ「重要な記録を選ぶ」という仕事を、複製の有無が異なる三つの書き方でしています。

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

一つ目は、`cloned()` で `Record` を、中の `String` も含めて丸ごと複製してから選んでいます。二つ目は、参照のまま選んでいるので複製は起きませんが、結果は元の `records` が生きている間しか使えません。三つ目は、必要なメッセージの部分だけを `&str` として借りています。

こうした複製を見つけるときに確かめる観点は、次の三つです。

1. `clone()` や `cloned()` が、本当に所有値が必要な場所にだけ置かれているか。結果を元のデータより長く使わないのであれば、参照の `Vec<&T>` で足りる。
2. 途中で `collect` して `Vec` を作り、それをすぐにまた `iter()` していないか。連鎖をそのままつなげれば、中間の `Vec` は要らない。
3. 最後に元のデータを使わないのであれば、`into_iter()` で所有権ごと流しているか。レコードは捨ててメッセージだけ残したいなら、`records.into_iter().map(|r| r.message)` と書けば、複製せずに `String` をそのまま移せる。

この観点は、次の節で読む配布コードにも表れています。配布コードの `at_least` が `impl Iterator<Item = &Record>` を返すようになっているのは、一つ目と二つ目の観点に対する答えです。呼び出し元はレコードを読むだけなので、複製も中間の `Vec` も作らず、参照をそのまま流しています。

## 12. 配布コードを読む：logsum に `query` を足す

ここからは、今回学んだことが配布コードの中でどう使われているかを見ていきます。第6回の時点で、`logsum` はレベル別の件数を数えるところまでできていました。今回はそこに `query` module を足し、記録の絞り込み、任意のキーでの数え上げ、頻出メッセージの抽出、伏せ字への置き換えという四つの処理を、イテレータとクロージャで書きます。完成例は [solutions/reference/src/query.rs](../solutions/reference/src/query.rs) にあります。四つの関数は、要素をどう受け取るかと、クロージャにどんな境界を付けるかが、それぞれ少しずつ違います。その違いを表にまとめておきます。

![配布コードを読む：logsum に query を足すの表（列：関数・受け取るもの・流れる要素・返すもの・クロージャ）](figures/tables/table-07.png)

表の一行目の `at_least` から見ていきます。この関数は `Vec` を作らず、イテレータそのものを返します。

```rust
pub fn at_least(records: &[Record], minimum: Level) -> impl Iterator<Item = &Record> + '_ {
    // minimum は Copy なので、move でクロージャに値を持たせる。records の借用とは独立している。
    records
        .iter()
        .filter(move |record| record.level >= minimum)
}
```

ここで、クロージャに付いている `move` を外すとどうなるかを考えてみます。`move` がないと、クロージャは引数の `minimum` を借用しようとします。ところが、このクロージャを含むイテレータは関数が返った後も動き続けるので、関数の引数というスタック上の値を、関数より長く借りることになってしまいます。そのため E0373 で拒否されます。第5節で触れた、第9回の `thread::spawn` で必要になる `move` と同じ規則です。また、戻り値の型の末尾にある `+ '_` は、「このイテレータは `records` を借りている」ということを型に書いたものです。これによって、呼び出し側は `records` を生かしたままイテレータを使わなければならない、という約束が型として表されます。

次の `count_by` は、寿命注釈が少し込み入っています。第6節で見た Fn 系の trait と、第3回で学んだ寿命とが、ちょうど交わる場所だからです。

```rust
pub fn count_by<'a, K, F>(records: &'a [Record], key: F) -> HashMap<K, usize>
where
    K: Eq + Hash,
    F: Fn(&'a Record) -> K,
{
    let mut counts = HashMap::new();
    for record in records {
        *counts.entry(key(record)).or_insert(0) += 1;
    }
    counts
}
```

この関数の境界を、寿命を書かずに `F: Fn(&Record) -> K` と書いたら、どうなるでしょうか。寿命を省略すると、それは「どんなに短い借用でも受け取れる関数」という意味になります。正式に書けば、高階の境界 `for<'b> Fn(&'b Record) -> K` です。すると `K` は、借用の長さに依存しない一つの型でなければならなくなります。ところが、`|r| r.message.as_str()` というクロージャは、引数から借りた `&str` を返すので、`K` が借用の長さに依存してしまいます。そのため、「lifetime may not live long enough」というエラーで拒否されます。そこで `'a` を明示し、「`records` と同じ期間の借用だけを受け取る」と書いておくと、`K` を `&'a str` という一つの型として扱えるようになります。`top_messages` の中で `count_by(records, |r| r.message.as_str())` と書けるのは、この注釈があるおかげです。

この場面には、よくある誤解があります。それは、寿命のエラーが出たら `clone()` で `String` にしてしまえばよいと思い込むことです。たしかに `|r| r.message.clone()` と書けばコンパイルは通りますが、その代わりメッセージの数だけ文字列を複製することになります。数え上げのキーは元の記録を借りれば十分なので、ここは注釈で解決するのが筋です。

三つ目の `top_messages` には、別の種類の落とし穴があります。よくある誤りは、`HashMap` の順をそのまま返してしまうことです。第9節で見たとおり、`HashMap` の反復順は実行ごとに変わりえます。同じ件数のメッセージの順が実行のたびに入れ替わってしまうと、テストの結果も、利用者が目で見たときの印象も安定しません。そこで、件数の降順、件数が同じならメッセージの昇順、というように、並べ替えの規則をきちんと決めておきます。

四つ目の `redact` でよくある誤りは、新しい `Vec` を作って返そうとすることです。シグネチャが `&mut [Record]` になっているので、この関数の契約は「受け取った記録をその場で変更する」ことです。第2節の `iter_mut()` を使う場面だといえます。

これら四つの関数を使って、`main` では WARN 以上の記録を頻出順に三件表示しています。

```rust
let serious: Vec<_> = at_least(&parsed.records, Level::Warn).cloned().collect();
for (message, count) in top_messages(&serious, 3) {
    println!("{count:>3} {message}");
}
```

ここで `cloned()` を使っているのは、`top_messages` が `&[Record]` を受け取る形になっているからです。第11節の観点に照らせば、この複製は本来なくせるはずのものです。`&Record` のイテレータを直接渡せる版にする方法は、事後課題で考えます。

実際に動かすときは、次のコマンドを使います。一行目が `logsum` 本体、二行目が第3節に対応する動作例です。

```sh
cargo run --locked --manifest-path lectures/07-collections-and-iterators/examples/demo/Cargo.toml -- shared/data/sample.log
cargo run --locked --manifest-path lectures/07-collections-and-iterators/examples/demo/Cargo.toml --bin lazy
```

動作例には、本文の節に対応する実行プログラムが四つ用意してあります。どの節と対応しているかは、次の表のとおりです。

![配布コードを読む：logsum に query を足すの表（列：プログラム・対応する節・内容）](figures/tables/table-08.png)

表で参照しているもの：[lazy](../examples/demo/src/bin/lazy.rs)、[closures](../examples/demo/src/bin/closures.rs)、[custom_iter](../examples/demo/src/bin/custom_iter.rs)、[maps](../examples/demo/src/bin/maps.rs)

## 13. テストは何を確かめているか

配布コードの中身を読んだので、次はそれを確かめるテストのほうを見ておきます。[requirements.rs](../solutions/reference/tests/requirements.rs) に入っている10件のテストは、それぞれ違う種類の誤実装を見つけられるように選んであります。なお、第3〜6回のテストも `tests/lesson03.rs` から `tests/lesson06.rs` にそのまま残っているので、以前の回の機能が壊れていないことも同時に確かめられます。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-09.png)

表の中で少し意外に見えるのが、`redact_empty_word_changes_nothing` でしょう。これは、`str::replace` の仕様から来ているテストです。`"abc".replace("", "*")` を実行すると、`"*a*b*c*"` が返ってきます。空文字列は、文字と文字の間のどの位置にも一致するからです。伏せる語として空文字列が渡されたときにこうなってしまうのは、利用者にとって意外な結果でしょう。ですから、入力が空のときにどうするかは、標準ライブラリの関数の振る舞いに任せるのではなく、自分の関数の契約として決めておきます。

## 14. 演習・事後課題・設計課題

テストが何を確かめているかがわかったところで、演習に移ります。授業内の演習は、この回の最後の[演習問題](#演習問題)にまとめてあります。`starter` を配布した直後の状態では、`cargo check` は成功しますが、`requirements` のテストは0件成功・6件失敗・4件保留になります。これは、`query.rs` の四つの関数の中身がまだ `todo!` になっているためです。ただし、第12節で説明した `count_by` のシグネチャは、寿命注釈も含めて配布済みなので、本体だけを書けば済むようになっています。最初は次のように一件ずつテストを動かしながら進めるとよいでしょう。

```sh
cd lectures/07-collections-and-iterators/exercises/starter
cargo test --locked at_least_keeps_order
```

演習に入る前に、診断例にも目を通しておきます。診断例は四つあり、本文の中ですでに名前を挙げたものです。各ファイルの先頭のコメントに答えが書いてあるので、まずどのエラーになるかを予測して書き留め、それからファイルを開いて答え合わせをします。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-10.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[fn_mut_as_fn.rs](../examples/diagnostics/fn_mut_as_fn.rs)、[fn_once_as_fn_mut.rs](../examples/diagnostics/fn_once_as_fn_mut.rs)、[collect_unknown.rs](../examples/diagnostics/collect_unknown.rs)

予測を書いたら、次のコマンドで四つのファイルをまとめてコンパイルし、それぞれの最初のエラー行を表示して照らし合わせます。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

授業の後に取り組む事後課題は、二つあります。一つは、授業中に通しきれなかった残り4件のテストを通すことです。もう一つは、`top_messages` を `&Record` のイテレータから受け取れる版に書き換え、第12節で見た `main` の `cloned()` をなくすことです。詳しくは [事後課題](../assignments/homework.md) にあります。

設計課題では、二段になった集計を設計します。具体的には、「メッセージの先頭語（最初の空白まで）ごとに、レベル別の件数を数える」関数です。外側のキーと内側のキーをどう持つか、表示の順序をどう決めるかが考えどころになります。手順は [設計課題の説明](#設計課題) にあります。

## 15. まとめと次回

最後に、今回の内容を振り返っておきます。要点は次の三つです。

- `iter()` は `&T`、`iter_mut()` は `&mut T`、`into_iter()` は（`Vec` に対しては）`T` を流す。読むだけなら借りる、最後に使うなら消費する。
- アダプタは遅延評価で、消費する操作を呼んだときに一要素ずつ流れる。中間の `Vec` は要らない。
- クロージャの捕まえ方が `Fn`・`FnMut`・`FnOnce` を決める。関数の引数には、呼ぶ回数と状態の変化から最も広い境界を選ぶ。

一方で、今回は扱わなかったものもあります。`DoubleEndedIterator` や `ExactSizeIterator` といった補助的な trait、`peekable`・`scan`・`chunk_by` といったアダプタ、`VecDeque` や `BinaryHeap` などのコレクションがそうです。どれも今回の考え方の延長で理解できるので、必要になったときに標準ライブラリの文書で調べれば十分です。

次回は、`logsum` をライブラリと薄いバイナリとに分け、引数の解析を `clap` に任せるようにします。ここまで `main` の中に手書きしてきた `--skip` の解析を、どのモジュールに置き、どこまでを `pub` にするのかを考えることになります。あわせて、統合テスト、ドキュメント、Lint、依存関係の管理も扱います。

## 一次資料

- [The Rust Programming Language 8. Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)：`Vec`、`String`、`HashMap`。
- [The Rust Programming Language 13. Iterators and Closures](https://doc.rust-lang.org/book/ch13-00-functional-features.html)：クロージャの捕捉、`Fn` 系の trait、イテレータ。
- [std::iter](https://doc.rust-lang.org/std/iter/index.html)：`iter`・`iter_mut`・`into_iter` の三つの形と、遅延評価の説明。
- [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)：アダプタと消費メソッドの一覧。
- [std::collections](https://doc.rust-lang.org/std/collections/index.html)：コレクションの選び方の指針。
- [std::collections::hash_map::Entry](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html)：`entry` API。

## 演習問題

`logsum` に `query` module を足す。記録の絞り込み・任意のキーでの数え上げ・頻出メッセージの抽出・伏せ字への置き換えを、イテレータとクロージャで書く。

### 実装の契約

`src` の他のmoduleは第6回の完成例と同じ。自分の第6回の解答を使ってもよい。対象は `src/query.rs` の四つの関数で、`count_by` の寿命注釈を含むシグネチャは配布済み。

#### at_least

`records.iter().filter(...)` をそのまま返す。`Vec` に集めない。クロージャには `move` で `minimum` を持たせる。比較は `>=` で、境界の重要度を含める。

#### count_by

`entry(key(record)).or_insert(0)` で一回の検索で数える。キー関数は `Fn` で受け取り、外の状態を書き換えない。シグネチャの `'a` は変えない。

#### top_messages

`count_by` でメッセージごとに数え、`(&str, usize)` の `Vec` にしてから、件数の降順・同数ならメッセージの昇順で並べ、`truncate(n)` する。

#### redact

`iter_mut` で一件ずつ借り、`word` を含むメッセージだけを `replace` で書き換える。書き換えた件数を返す。空の `word` では何もしない。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 設計課題

シグネチャもテストも自分で決める課題です。starter の `logsum` に module を一つ足して取り組みます。

「メッセージの先頭語（最初の空白まで）ごとに、レベル別の件数を数える」関数を設計してください。たとえば `ERROR|disk full` と `WARN|disk slow` は、先頭語 `disk` のもとで ERROR 1件・WARN 1件になります。

決めること：

- 戻り値の型。`HashMap<&str, HashMap<Level, usize>>`、`BTreeMap` を使う版、先頭語とレベルの組をキーにした `HashMap<(&str, Level), usize>`、独自の構造体、のどれにするか。
- 先頭語を借用で持つか、`String` で所有するか。呼び出し側でどれくらいの期間使う想定か。
- 今回の `count_by` を再利用できるか。できない場合は、何が足りないか。
- 出力の順序をどう決めるか。

提出するもの：

- シグネチャと実装、選んだ型の理由。
- テスト。空入力、先頭語のないメッセージ（空白で始まる・一語だけ）、全角空白を含むメッセージを必ず入れる。
- `main` からどう表示するかの例。

評価するのは、型の選択と、その理由の説明が一致しているかです。
