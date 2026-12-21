# 第9回 講義テキスト：並行処理と共有状態

授業時間: 120分 / Rust edition 2024

## この回で学ぶこと

第8回で、`logsum` は引数で渡された複数のファイルを読めるようになりました。ただ、その読み込みを担当する `load_all` は、ファイルを一つずつ順番に読んでいます。ファイルの数が多くなってくると、読み込みを同時に進めたくなるのは自然なことでしょう。そこで今回は、「複数の処理を同時に動かすとき、データをどう受け渡すか」という問いを立てて、並行処理を扱います。

並行処理というと、まったく新しい規則を覚えなければならないように感じるかもしれません。しかしRustの並行処理は、第2回から使ってきた所有権と借用の規則の延長線上にあります。スレッドへ値を渡すことは所有権の移動であり、複数のスレッドから同じ値を読むことは共有参照です。そこに `Send` と `Sync` という二つの trait が加わり、「この型はスレッドをまたいで渡せるか」「複数のスレッドで共有できるか」をコンパイラが検査します。その結果、データ競合、つまり同じメモリへの同期されない同時アクセスは、コンパイルが通った時点で起こらなくなります。

ただし、型の検査で防げるのはデータ競合までです。デッドロックや、処理の順序に依存した論理的な誤りまでは、型では防げません。どこまでが型の仕事で、どこからが設計の仕事なのか、という線引きも今回の大事な内容です。

この本文は、授業中に参照するためのものであると同時に、授業後に自分で読み返して復習するためのものでもあります。各節に載せたコード例は、どれも単独でコンパイルして実行できるようにしてあります。

授業はおおよそ次の表の時間配分で進めます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- スレッドを起動し、`join` で終了と結果（成功・失敗・パニック）を受け取れる。
- `thread::spawn` と `thread::scope` の違いを、借用できるかどうかで説明できる。
- `Send` と `Sync` の意味を、`Rc`・`RefCell`・`Arc`・`Mutex` を例に説明できる。
- 共有状態とメッセージ送信を、目的に応じて選べる。
- rayon の `par_iter` で、順序を保ったままデータ並列に書き換えられる。
- 型で防げる競合と、防げない競合を区別して説明できる。

## 1. スレッドを起動し、終わりを待つ

まずは、スレッドを一本起動して、その終わりを待つところから始めます。`std::thread::spawn` にクロージャを渡すと、新しいOSスレッドが作られ、そのクロージャがそこで動き始めます。`spawn` の戻り値は `JoinHandle<T>` という値で、これは起動したスレッドの終わりを待つためのものです。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    // spawn はすぐに戻る。クロージャは別のスレッドで動き始める
    let handle = thread::spawn(|| {
        let sum: u64 = (1..=1_000).sum();
        sum // クロージャの戻り値が、join の結果になる
    });

    println!("main は待たずに先へ進む");

    // join は終わるまで待ち、Result<T, パニックの中身> を返す
    let sum = handle.join().expect("ワーカーはパニックしない");
    println!("sum = {sum}");
}
```

実行すると、「main は待たずに先へ進む」という表示が出てから合計が表示されます。`spawn` はスレッドを起動するとすぐに戻ってくるので、`main` はその間も先へ進んでいるわけです。そして `join` を呼んだところで、スレッドが終わるまで待ち、クロージャの戻り値を受け取ります。

`main`とワーカーがそれぞれ何をしているのかを、時間の流れに沿って図にすると、次のようになります。

![mainはspawnでワーカーを起動するとすぐに先へ進み、表示を行ってからjoinで終わりを待つ。ワーカーはクロージャを実行して合計を返し、それがjoinの結果になる。ワーカーがパニックした場合は、そのスレッドだけが終わり、joinがErrを返して、mainは動き続ける。](figures/spawn-join-timeline.png)

図1：`spawn` の後も、起動元は先へ進む。結果もパニックも、`join` で受け取る。

ここで `join` の戻り値が `Result` になっていることに注目してください。スレッドの中でパニックが起きると、そのスレッドだけが巻き戻されて終わり、`join` が `Err` を返します。言い換えると、別のスレッドで起きたパニックは、起動元へ自動的には伝わってきません。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| -> u32 {
        let lines: Vec<&str> = Vec::new();
        lines[0].len() as u32 // 空の Vec を添字で読むのでパニックする
    });
    match handle.join() {
        Ok(n) => println!("ok: {n}"),
        Err(_) => println!("ワーカーがパニックした。main は動き続ける"),
    }
}
```

この例では、空の `Vec` を添字で読もうとしてスレッドがパニックしますが、`main` は `join` の `Err` を受け取って、そのまま動き続けます。（実行すると、標準エラーにパニックのメッセージが出た後で、`main` の行が表示されます。）

反対に、起動元のほうが先に終わってしまうとどうなるでしょうか。`main` が終わると、プロセス全体が終わり、まだ動いているスレッドも止められてしまいます。そのため、`join` を忘れると、スレッドの仕事が途中で捨てられたり、結果を受け取れなかったりします。スレッドを起動したら、どこかで必ず終わりを待つ、ということを覚えておいてください。

## 2. `move` と `'static`：スレッドへ値を渡す

前の節の例では、スレッドの中で使う値をすべてクロージャの中で作っていました。実際には、起動元にある値をスレッドへ渡したい場面のほうが多いでしょう。ところが、`thread::spawn` に渡すクロージャには `'static` という条件が付いています。起動したスレッドは、起動元の関数よりも長く生き続けるかもしれません。そのため、起動元のローカル変数への参照をクロージャに持たせることは許されないのです。

そこで使うのが、第7回で見た `move` です。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let lines = vec!["INFO|a".to_string(), "ERROR|b".to_string()];
    // move を付けると、クロージャが lines の所有権を持って行く
    let handle = thread::spawn(move || lines.len());
    println!("{}", handle.join().unwrap());
    // ここで lines を使うと E0382。所有権はもうスレッドへ移っている
}
```

`move` を付けると、クロージャは `lines` の所有権を持ってスレッドへ行きます。所有権ごと渡してしまえば、起動元の関数がいつ終わっても問題はありません。逆に `move` を付けないと、クロージャは `lines` を借用しようとするので、E0373 になります（[spawn_borrow.rs](../examples/diagnostics/spawn_borrow.rs)）。

ここで、よくある誤解に触れておきます。それは、`move` を付ければ別スレッドで動くのだと思い込むことです。別のスレッドで動かしているのは `thread::spawn` のほうです。`move` は、クロージャが外の変数を「借用」ではなく「所有」して取り込む、という指定にすぎません。スレッドとは関係がなく、第7回で見たように普通のクロージャにも付けられます。

所有権の移動である以上、一つの値を二つのスレッドへ `move` することはできません。一つ目のスレッドに渡した時点で、所有権が移ってしまうからです（[moved_twice.rs](../examples/diagnostics/moved_twice.rs)、E0382）。このような場合は、スレッドごとに別の値を渡すか、第5節で扱う `Arc` を使って所有を共有します。たとえば `thread::spawn` で各スレッドにファイルのパスを渡したいなら、次の例のように `paths.iter().cloned()` で `PathBuf` を一つずつ複製し、スレッドごとに自分専用のパスを持たせます。

<!-- standalone -->
```rust
use std::path::PathBuf;
use std::thread;

fn main() {
    let paths = vec![PathBuf::from("a.log"), PathBuf::from("b.log")];
    let handles: Vec<_> = paths
        .iter()
        .cloned() // &PathBuf を PathBuf に複製する
        .map(|path| thread::spawn(move || path.display().to_string()))
        .collect(); // ここで全スレッドを起動しきる
    for handle in handles {
        println!("{}", handle.join().unwrap());
    }
    println!("元の paths も使える: {}", paths.len());
}
```

元の `paths` は複製の元として残っているので、最後の行でも使えています。この形をもう少し発展させたものが、配布コードの読み込み処理です。

![独立して処理し、入力順に結果をまとめる。入力パスの列：パスのスライスを借用のまま scope へ渡す。スレッドごとのResult：ファイル読取と解析は独立に進む。入力順にjoinしてcollect：最初の失敗を返し、残りはscopeがjoinする](figures/worker-results.png)

図2：配布コードの `load_scoped` の形。各ワーカーはパスを借用し、全ハンドルを入力順に `join` する。

図2は、配布コードの `load_scoped` がどう動くかを描いたものです。ここでは各ワーカーがパスを借用していますが、それを可能にする仕組みは次の節で扱います。

その前に、上の例の `collect` の位置について補足しておきます。実は `collect` をどこに置くかには意味があります。第7回で見たとおり、イテレータは遅延評価なので、`map` を書いただけではスレッドは一本も起動しません。もし `for handle in paths.iter().map(spawn)` と書いて、ループの中で `join` してしまうと、「一つ起動して、終わるまで待つ」の繰り返しになり、結局は逐次処理と変わらなくなります。先に `collect` してすべてのスレッドを起動しきってから、改めて `join` していくことで、初めて同時に動くようになるのです。

## 3. `thread::scope`：借用をスレッドへ渡す

前の節では、`'static` の条件があるために、所有権ごと渡すか複製して渡すしかありませんでした。ところで、この条件はもともと「スレッドが起動元より長く生きるかもしれない」という心配から来ていたのでした。そうであれば、スレッドが必ず先に終わることさえ保証できれば、借用を渡しても問題はないはずです。その保証を与えてくれるのが `std::thread::scope` です。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let lines = vec!["INFO|起動", "ERROR|失敗", "WARN|注意", "ERROR|再試行"];
    let (front, back) = lines.split_at(2); // どちらも lines への借用

    // scope の閉じ括弧で、中で起動したスレッドはすべて join される
    let total = thread::scope(|s| {
        let a = s.spawn(|| front.iter().filter(|l| l.starts_with("ERROR")).count());
        let b = s.spawn(|| back.iter().filter(|l| l.starts_with("ERROR")).count());
        a.join().unwrap() + b.join().unwrap()
    });

    println!("errors = {total}");
    println!("lines はまだ使える: {}", lines.len());
}
```

この例には、`move` も `clone` も出てきません。`front` と `back` を、借用のままスレッドへ渡しています。`scope` の閉じ括弧のところで、中で起動したスレッドはすべて `join` されることが決まっているので、`scope` から戻った時点ですべてのスレッドが終わっています。そのため、借用が `lines` より長く残ることは起こりえず、最後の行でも `lines` をそのまま使えます。

`lines`の借用と、`scope`の閉じ括弧との関係を図にすると、次のようになります。

![mainが所有するlinesを分けたfrontとbackを、thread::scopeの中で起動したスレッドaとbが借用のまま読み、ERRORを数える。scopeの閉じ括弧で中のスレッドはすべてjoinされるので、scopeの後は借用が終わり、linesをまた使える。](figures/scope-borrow.png)

図3：スレッドが `scope` より長く生きないことが保証されるので、`'static` でない借用を渡せる。

一つのデータを分割して並行に処理する、という用途であれば、`thread::scope` が最も素直な書き方です。`Arc` を持ち出す必要もありません。今回の `logsum` の `batch::load_scoped` も、この形でファイルごとにスレッドを立てています。

```rust
pub fn load_scoped(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError> {
    thread::scope(|scope| {
        // 先に全スレッドを立ててから join する。立てるたびに join すると順次実行と変わらない
        let handles: Vec<_> = paths
            .iter()
            // path は &PathBuf。policy は Copy なので move で各スレッドへ複製される
            .map(|path| scope.spawn(move || load(path, policy)))
            .collect();
        handles
            .into_iter()
            // join の Err はスレッドの panic。握りつぶさず呼び出し元へ伝え直す
            .map(|handle| handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect() // Result<Vec<_>, _> へ。入力順で最初の Err を返す
    })
}
```

コメントにも書いてあるとおり、ここでも先に全スレッドを立ててから `join` しています。`join` が `Err` を返すのはスレッドがパニックしたときなので、それを握りつぶさずに `resume_unwind` で呼び出し元へ伝え直しています。

一つ紛らわしいのは、ここにも `move` が出てくることです。この `move` は、`path`（型は `&PathBuf`、つまり参照そのもの）と `policy` をクロージャへ移すためのものです。参照を移しても、それが指している `PathBuf` の持ち主は、呼び出し元の `paths` のまま変わりません。移動しているのはあくまで参照という小さな値だけです。

## 4. `Send` と `Sync`

ここまで、スレッドへ値を渡す方法として、所有権の移動と借用の二つを見てきました。では、どんな型の値でもスレッドへ渡せるのかというと、そうではありません。スレッドをまたいで値を扱えるかどうかは、`Send` と `Sync` という二つの trait で決まります。どちらもメソッドを一つも持たない、目印としての trait（マーカートレイト）で、プログラマが実装を書くのではなく、型の構成を見てコンパイラが自動で実装します。

![Sendは値の所有権を別のスレッドへ移してよいこと、Syncは共有参照を複数のスレッドで同時に持ってよいこと。StringやArc<Mutex<T>>は両方を満たす。Rcはどちらも満たさない。RefCellやCellはSendだがSyncではない。](figures/send-sync.png)

図4：`thread::spawn` に渡すクロージャは `Send` が必要。共有するなら `Arc`、変更も共有するなら `Arc<Mutex<T>>`。

図4の内容を、それぞれの trait の意味と、実装しない代表的な型とで表にまとめると次のようになります。

![Send と Syncの表（列：trait・意味・実装しない代表例）](figures/tables/table-02.png)

二つの trait の関係は、「`T: Sync` であることと、`&T: Send` であることは同じ」と定義されています。つまり、共有参照をほかのスレッドへ渡してよい、というのが `Sync` の中身です。

この検査が実際にどこで働くかというと、`thread::spawn` は、渡されたクロージャとその戻り値に `Send + 'static` を要求しています。そのため、たとえば `Rc` を `move` で渡そうとすると、E0277 になります（[rejected.rs](../examples/diagnostics/rejected.rs)）。`Rc` と `Arc` を並べて比べてみます。

<!-- standalone -->
```rust
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

fn main() {
    let local = Rc::new(5);
    let alias = Rc::clone(&local); // 参照カウントを非原子的に +1
    println!("Rc: {} owners", Rc::strong_count(&alias));
    // thread::spawn(move || println!("{alias}")); // E0277: Rc<i32> cannot be sent

    let shared = Arc::new(5);
    let other = Arc::clone(&shared); // 参照カウントを原子的に +1
    let handle = thread::spawn(move || *other * 2);
    println!("Arc: {}", handle.join().unwrap());
}
```

`Rc` が `Send` でないのには理由があります。`Rc` の参照カウントの増減は、普通の整数の演算で行われています。もし二つのスレッドが同時に `clone` すると、片方の加算が失われてしまい、まだ使われている値が解放されてしまうおそれがあるのです。これに対して `Arc`（Atomically Reference Counted）は、カウントを原子的な命令で増減します。少し遅くなる代わりに、スレッドをまたいでも安全に使えます。

同じ理屈は `RefCell` にも当てはまります。`RefCell` は、借用の規則を実行時に検査する型でした。その検査に使っているカウンタも非原子的なので、`RefCell` は `Sync` ではありません。`thread::scope` を使って `&RefCell` を二つのスレッドへ渡そうとすると、やはり E0277 になります（[refcell_shared.rs](../examples/diagnostics/refcell_shared.rs)）。

自分で定義した構造体の場合はどうなるでしょうか。構造体は、フィールドがすべて `Send` なら `Send` になり、すべて `Sync` なら `Sync` になります。逆にいうと、構造体に `Rc` のフィールドを一つ足しただけで、その構造体はスレッドへ渡せなくなります。そのときのエラーメッセージは、「within `Record`, the trait `Send` is not implemented for `Rc<..>`」のような形で、どのフィールドが原因なのかを教えてくれます。

## 5. 共有状態：`Arc` と `Mutex`

前の節で、所有を共有するには `Arc` を使えばよいことがわかりました。ただ、`Arc` が与えてくれるのは共有参照だけなので、それだけでは中の値を書き換えられません。複数のスレッドが同じ値を書き換えたいときは、次の二つの役割を組み合わせる必要があります。

- `Arc<T>`：値の所有者を複数にする。最後の所有者が落ちたときに値を解放する。
- `Mutex<T>`：中の値に、同時に一つのスレッドだけが触れるようにする。

この組み合わせは、単一スレッドで使っていた `Rc<RefCell<T>>` と、役割が一対一で対応しています。

![共有状態：Arc と Mutexの表（列：役割・単一スレッド・複数スレッド）](figures/tables/table-03.png)

表のとおり、`Rc` が `Arc` に、`RefCell` が `Mutex` に置き換わっただけです。実際に、四つのスレッドから一つのカウンタに足し込む例を見てみます。

<!-- standalone -->
```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let count = Arc::new(Mutex::new(0_usize));
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let count = Arc::clone(&count); // 所有者を一つ増やしてスレッドへ渡す
            thread::spawn(move || {
                let found = (i + 1) * 10; // ロックの外で重い処理をする想定
                let mut total = count.lock().unwrap(); // MutexGuard<usize>
                *total += found;
                // total がここで drop され、ロックが外れる
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("total = {}", count.lock().unwrap()); // 10+20+30+40 = 100
}
```

各スレッドに渡す前に `Arc::clone` で所有者を一つ増やし、スレッドの中では `lock()` でロックを取ってから値を書き換えています。ここで大事なのは、`lock()` が返す `MutexGuard` という値です。これはロックを持っていることを表す値で、ガードが生きている間だけ中身に触れることができ、ガードが `drop` されるとロックが外れます。そのため、ロックを外し忘れるという誤りが、構造上起こりません。JavaやPythonでは `unlock` や `release` を `finally` に書いておく必要がありましたが、Rustではそれを所有権の終わり、つまり `drop` が肩代わりしてくれているわけです。

もう一つ、`lock()` の戻り値が `Result` になっていることにも理由があります。ロックを持ったままのスレッドがパニックすると、そのロックは「汚染（poisoned）」された状態になります。中の値が更新の途中で放り出されたかもしれない、という印です。`lock()` が `Err` を返したとき、`unwrap()` でパニックを連鎖させるのか、呼び出し元へ返す失敗に変換するのかは、呼び出し元が部分的な結果をどう扱いたいかによって決めます。

ここで、Javaと比べてみると違いがよくわかります。Javaで `Mutex` に相当するのは `synchronized` や `ReentrantLock` ですが、守られる値とロックとは別々の変数になっています。そのため、ロックを取らずにフィールドへ触ってしまっても、コンパイラは止めてくれません。

<!-- compare -->
```java
class Main {
    static int unsafeCount = 0;
    static int safeCount = 0;
    static final Object lock = new Object();

    public static void main(String[] args) throws InterruptedException {
        Runnable work = () -> {
            for (int i = 0; i < 100_000; i++) {
                unsafeCount++; // 同期なし。コンパイルは通る
                synchronized (lock) { safeCount++; }
            }
        };
        Thread a = new Thread(work), b = new Thread(work);
        a.start(); b.start(); a.join(); b.join();
        System.out.println("safe=" + safeCount + " unsafe<=200000: " + (unsafeCount <= 200_000));
    }
}
```

この例の `unsafeCount` は、実行するたびに 200000 より小さい値になりえます。同期なしで加算しているので、ときどき加算が失われるのです。Rustで同じことを `static mut` や共有参照越しに書こうとすると、`unsafe` を使わない限りコンパイルが通りません。しかもこの講座のクレートはすべて `unsafe_code = "forbid"` に設定してあるので、そもそも書くことができません。

## 6. ロックの範囲、デッドロック、`RwLock` とアトミック

`Mutex` を使えば安全に共有できることはわかりましたが、ロックには代償もあります。あるスレッドがロックを持っている間、ほかのスレッドは待たされるのです。たとえば、ロックを取ったままファイルを読むと、その読み込みが終わるまで、ほかのスレッドは何もできません。共有カウンタで件数を集めるのであれば、ファイルの読み込みと解析はロックの外で済ませておき、結果を足す加算だけをロックの中で行うようにします。

![lockを呼ぶとMutexGuardが返り、ガードが生きている間ほかのスレッドは待つ。ガードがスコープを抜けて破棄されると、ロックが外れる。ファイルの読み込みはロックの外で行い、結果を足すときだけロックを取る。](figures/mutex-guard.png)

図5：ロックを持つのは、共有の値に触れる間だけにする。時間のかかる処理はガードを作る前に済ませる。

図5のように、ロックを持つのは共有の値に触れている間だけにして、時間のかかる処理はガードを作る前に済ませておくのが基本です。

では、ガードはいつまで生きているのでしょうか。これは、ガードを変数に束縛するかどうかで変わってきます。

<!-- standalone -->
```rust
use std::sync::Mutex;

fn main() {
    let queue = Mutex::new(vec![1, 2, 3]);

    // 式の中で一時的に使ったガードは、その文の終わりで drop される
    let first = queue.lock().unwrap().first().copied();
    println!("{first:?}");

    // 変数に束縛したガードは、ブロックの終わりまで生きる
    {
        let mut guard = queue.lock().unwrap();
        guard.push(4);
    } // ここでロックが外れる

    // 明示的に早く外したいときは drop を呼ぶ
    let mut guard = queue.lock().unwrap();
    guard.retain(|n| n % 2 == 0);
    drop(guard);

    println!("{:?}", queue.lock().unwrap());
}
```

最初の `let first = ..` のように、式の中で一時的に使ったガードは、その文の終わりで `drop` されます。一方、`let mut guard = ..` と変数に束縛したガードは、そのブロックの終わりまで生き続けます。ブロックの途中で早めにロックを外したいときは、最後の例のように `drop` を明示的に呼びます。

ロックが一つなら、気をつけるのは範囲だけで済みます。しかし、ロックを二つ使うようになると、取る順番にも注意が必要になります。スレッドAが `a` を持ったまま `b` を待ち、同時にスレッドBが `b` を持ったまま `a` を待つと、どちらも永久に先へ進めなくなります。これがデッドロックで、型の検査では防ぐことができません。対策は、すべてのスレッドが同じ順番でロックを取る、と決めておくことです。

<!-- standalone -->
```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let errors = Mutex::new(0);
    let warnings = Mutex::new(0);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                // どのスレッドも errors → warnings の順で取る。逆順で取るスレッドがあると止まりうる
                let mut e = errors.lock().unwrap();
                let mut w = warnings.lock().unwrap();
                *e += 1;
                *w += 2;
            });
        }
    });
    println!("{} {}", errors.lock().unwrap(), warnings.lock().unwrap());
}
```

この例では、どのスレッドも `errors` → `warnings` の順でロックを取っています。もし一つでも逆の順で取るスレッドがあると、止まってしまう可能性が生まれます。

また、用途によっては、`Mutex` よりも適した型があります。読むことが多く、書くことが少ない値であれば、`RwLock` を使います。読み取りのロックは同時に何本でも取れて、書き込みのロックだけが一本に限られるので、読み手どうしが待たされずに済みます。さらに、整数を一つ数えるだけであれば、ロックそのものが要らない `AtomicUsize` で足ります。

<!-- standalone -->
```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let lines = ["ERROR|a", "INFO|b", "ERROR|c", "ERROR|d"];
    let errors = AtomicUsize::new(0);
    thread::scope(|s| {
        for chunk in lines.chunks(2) {
            let errors = &errors; // AtomicUsize は Sync なので、借用を渡せる
            s.spawn(move || {
                let n = chunk.iter().filter(|l| l.starts_with("ERROR")).count();
                // 独立したカウンタには Relaxed で足りる
                errors.fetch_add(n, Ordering::Relaxed);
            });
        }
    });
    println!("errors = {}", errors.load(Ordering::Relaxed));
}
```

`AtomicUsize` は `Sync` なので、`thread::scope` の中では借用のまま各スレッドへ渡せます。各スレッドは自分の担当分を数え終えてから、`fetch_add` で一度だけ足し込んでいます。

ここで出てきた `Ordering` は、その操作の前後にあるほかのメモリ操作との順序を、どこまで保証するかを指定するものです。独立したカウンタであれば `Relaxed` で足りますし、ある値を書いたことを旗で知らせるような使い方なら `Release` と `Acquire` の組を使います。詳しい規則は発展編の内容になるので、迷ったときは `Mutex` を使っておくのが安全です。動作例の [atomic_rwlock](../examples/demo/src/bin/atomic_rwlock.rs) では、`RwLock` とアトミックを並べて動かせます。

## 7. メッセージ：チャネルで結果を送る

ここまでは、複数のスレッドが一つの値を共有して書き換える方式を見てきました。けれども、そもそも共有しなければ、ロックの範囲やデッドロックに悩む必要もありません。そこで、各スレッドが自分の結果を「送る」という、もう一つの方式があります。`std::sync::mpsc::channel` は、送信側の `Sender` と受信側の `Receiver` を一組作ります。mpsc は multiple producer, single consumer の略で、その名前のとおり、送信側は複製して何本も持てますが、受信側は一つだけです。

二つの方式の違いを、同じ集計を例にして図で比べてみます。

![どこで合計を更新するかを比較する。Arc<Mutex<usize>>：各ワーカーが短いロックで加算。mpscチャネル：各ワーカーは件数を送信する。受信側：一箇所で合計。全送信者の終了も管理](figures/shared-or-channel.png)

図6：同じ集計を、共有したカウンタへの加算と、結果の送信の二通りで書く。

図6のように、共有状態の方式では各ワーカーが短いロックを取って加算し、チャネルの方式では各ワーカーは件数を送るだけで、合計は受信側の一箇所で行います。チャネルの方式をコードで書くと、次のようになります。

<!-- standalone -->
```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let files = vec!["INFO|a\nERROR|b", "WARN|c", "ERROR|d\nERROR|e\nINFO|f"];
    let (tx, rx) = mpsc::channel();
    for (index, text) in files.into_iter().enumerate() {
        let tx = tx.clone(); // スレッドごとに送信側を複製する
        thread::spawn(move || {
            let count = text.lines().count();
            tx.send((index, count)).unwrap(); // 値の所有権ごと送る
        });
    }
    drop(tx); // 手元の送信側を落とさないと、下の for が終わらない

    // 全送信側が drop されると、rx の反復が終わる
    let mut results: Vec<_> = rx.iter().collect();
    results.sort(); // 届く順はスレッドの終了順。入力順に並べ直す
    println!("{results:?}");
}
```

チャネルで送った値は所有権ごと移るので、送った後の値に送信側が触れることはありません。共有もロックも要らない、というのがこの方式の利点です。Goの「メモリを共有して通信するのではなく、通信によってメモリを共有する」という考え方と同じものです。また、届く順番はスレッドが終わった順になるので、入力の順に並べ直すために `index` も一緒に送り、最後に `sort` しています。

この方式でよくある誤りは、`drop(tx)` を忘れることです。`rx.iter()` や `for result in rx` は、送信側がすべて落ちるまで「まだ届くかもしれない」と待ち続けます。各スレッドに渡したのは `tx` の複製なので、元の `tx` を `main` が持ったままだと、すべてのスレッドが終わってもループが終わらず、プログラムが止まったように見えてしまいます。

もう一つ、チャネルの容量にも気を配っておく必要があります。`mpsc::channel` は、送信側が待たされることのない、上限のないチャネルです。そのため、受信が追いつかないと、メモリにいくらでも溜まっていきます。これに対して `mpsc::sync_channel(n)` は容量 `n` の上限付きのチャネルで、満杯になると送信側が待たされます。生産が速く消費が遅い場面では、上限付きにしておくと溜まりすぎを防げます。

<!-- standalone -->
```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    // 容量 2。受信側が取り出すまで、3 つ目の send は待たされる
    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    let producer = thread::spawn(move || {
        for n in 1..=5 {
            tx.send(n).unwrap();
        }
    });
    let received: Vec<u32> = rx.iter().collect();
    producer.join().unwrap();
    println!("{received:?}");
}
```

この例では容量を2にしているので、受信側が取り出すまで、3つ目の `send` は待たされます。それでも最終的には五つの値がすべて届きます。

ここまでで、共有状態とメッセージという二つの方式がそろいました。両者をいくつかの観点で比べたのが次の表です。どちらを選ぶかは、この表の観点に照らして決めることになります。

![メッセージ：チャネルで結果を送るの表（列：観点・共有状態（Arc<Mutex<T>>）・メッセージ（mpsc））](figures/tables/table-04.png)

## 8. スレッド数を制限する

前の節までの例では、仕事一つにスレッドを一本起動していました。配布コードの `load_scoped` も同じで、ファイル一つにつきスレッドを一つ起動します。ということは、ファイルが千個あればスレッドも千本になり、OSの資源を使い切ってしまうおそれがあります。事後課題のテスト `many_files_scoped` は、64個のファイルで動くことを確かめていますが、上限そのものは決めていません。上限をどう設計するかは、この回の設計課題で考えてもらいます。

仕事の数が多いときによく使われるのが、スレッドの本数を固定しておき、仕事をチャネルで配っていく「ワーカープール」という形です。第7節のチャネルを、仕事を配る側と結果を集める側の両方に使います。

<!-- standalone -->
```rust
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

fn main() {
    let (job_tx, job_rx) = mpsc::channel::<u32>();
    // Receiver は一つしかないので、ワーカーで分け合うために Arc<Mutex<_>> で包む
    let job_rx = Arc::new(Mutex::new(job_rx));
    let (result_tx, result_rx) = mpsc::channel();

    let workers: Vec<_> = (0..3)
        .map(|_| {
            let job_rx = Arc::clone(&job_rx);
            let result_tx = result_tx.clone();
            thread::spawn(move || {
                loop {
                    // let 文の終わりでガードが drop される。ロックは recv の間だけ
                    let job = job_rx.lock().unwrap().recv();
                    let Ok(n) = job else { break };
                    result_tx.send(n * n).unwrap();
                }
            })
        })
        .collect();
    drop(result_tx);

    for n in 1..=10 {
        job_tx.send(n).unwrap();
    }
    drop(job_tx); // 仕事の送信を閉じると、各ワーカーの recv が Err になって終わる

    let total: u32 = result_rx.iter().sum();
    for worker in workers {
        worker.join().unwrap();
    }
    println!("sum of squares = {total}"); // 385
}
```

三本のワーカーが、仕事のチャネルから数を受け取り、二乗して結果のチャネルへ送っています。`Receiver` は一つしかないので、三本のワーカーで分け合うために `Arc<Mutex<_>>` で包んでいます。仕事を送り終えたら `drop(job_tx)` で送信を閉じ、それによって各ワーカーの `recv` が `Err` を返してループを抜ける、という仕組みです。

仕事と結果がどう流れるのかを図にすると、次のようになります。

![mainは1から10の仕事を仕事のチャネルへ送り、送り終えたらdrop(job_tx)で閉じる。仕事のチャネルの受信側はArc<Mutex<Receiver>>で包まれ、三本のワーカーが分け合って受け取り、二乗した値を結果のチャネルへ送る。mainは結果を合計して385を得る。](figures/worker-pool.png)

図7：スレッドの本数を固定し、仕事をチャネルで配る。送信側を閉じることが、ワーカーに終わりを伝える。

ここで、受信を `let job = ...;` という独立した文に分けているのには理由があります。もし `while let Ok(n) = job_rx.lock().unwrap().recv() { ... }` と書くと、条件式の中で作られたガードは、ループの本体が終わるまで生き続けます。第6節で見たガードの寿命の規則によるものです。そうなると、本体を処理している間もロックが外れず、ほかのワーカーは仕事を受け取れません。結果は正しいまま、速さだけが逐次処理と同じになってしまうので、テストでは気付けない誤りです。動作例の [worker_pool](../examples/demo/src/bin/worker_pool.rs) は、この形に結果の並べ直しを加えたものです。

とはいえ、実務でこのようなプールを自分で書くことは多くありません。データ並列のためのライブラリ rayon を使うのが普通でしょう。`logsum` の `batch::load_rayon` も rayon を使っていて、本体はわずか一行です。

```rust
use rayon::prelude::*; // par_iter などを使えるようにする trait 群

pub fn load_rayon(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError> {
    // iter を par_iter に変えるだけ。要素の処理がプールのスレッドに分配される
    paths.par_iter().map(|path| load(path, policy)).collect()
}
```

これを使うために、`Cargo.toml` には `rayon = "=1.12.0"` を足します。rayon は、最初に使われたときに論理CPUの数だけスレッドを持つプールを一つ作り、以後はそれを使い回します。ですから、ファイルが千個あってもスレッドが千本になることはありません。また、`par_iter` の `collect` は、処理が終わった順ではなく入力の順で結果を並べます。`Result` へ `collect` した場合は、入力の順で最初の `Err` が返ってきます。

rayon は、仕事を「盗み合う」（work stealing）方式で動いています。手の空いたスレッドが、ほかのスレッドに残っている仕事を取りに行くのです。そのため、上の自前のプールと違って、仕事の配り方を自分で書く必要がありません。その代わりに、クロージャには `Fn + Send + Sync` が求められます。複数のスレッドが同じクロージャを同時に呼ぶからです。したがって、クロージャの中から外の `Vec` に `push` しようとすると、`&mut` を共有することになってコンパイルが通りません。結果は `collect` か `reduce` で集めます。

他の言語では、Pythonの `concurrent.futures.ThreadPoolExecutor.map` や、Javaの `parallelStream()` がこれに相当します。Javaの `parallelStream().forEach` は順序を保証しませんが、`collect` は順序を保ちます。rayon もこれと同じで、`for_each` は順序を保証せず、`collect` は順序を保ちます。Pythonで同じことを書くと次のようになります。

<!-- compare -->
```python
from concurrent.futures import ThreadPoolExecutor

def count_lines(text):
    return len(text.splitlines())

files = ["INFO|a\nERROR|b", "WARN|c", "ERROR|d\nERROR|e\nINFO|f"]
with ThreadPoolExecutor(max_workers=3) as pool:
    print(list(pool.map(count_lines, files)))  # map は入力順で返す
```

最後に一つ補足しておきます。ファイルの読み込みのように、I/Oを待つ時間が長い処理では、スレッドを増やしても速くなるとは限りません。ディスクが一つしかなければ、読み込みはそこで順番待ちになるからです。この講座では速度を測っていないので、並行化すると「速くなる」とは書いていません。I/O待ちを多数さばくための方法は、次回の非同期処理で扱います。

## 9. 失敗とパニックを取りこぼさない

ここまでの例は、ほとんどがうまくいく場合でした。しかし並行処理では、失敗の扱いが逐次処理より複雑になります。並行処理の失敗には三種類あります。仕事そのものの失敗（ファイルがない、など）、スレッドのパニック、そしてスレッドの起動数の上限です。

このうち前の二つは、`join` の結果に二重の `Result` として現れます。外側の `Ok`/`Err` はスレッドの終わり方、つまり正常に終わったかパニックしたかを表し、内側の `Result` は仕事の結果を表します。

失敗を見つけたときにどう振る舞うべきかを、図にしました。

![エラーを見付けても、終了管理を続ける。一部のワーカーが失敗：collect が入力順で最初の Err を選ぶ。残りのハンドル：scope の終わりで必ず join される。呼び出し元へ返す：Err。部分結果を成功とはしない](figures/drain-before-return.png)

図8：失敗を見付けても、残りのハンドルをすべて `join` してから `Err` を返す。

図8の要点は、失敗を見つけても、残りのハンドルをすべて `join` してから `Err` を返す、ということです。`thread::spawn` で立てたスレッドの場合、失敗を見つけた時点で `return` してしまうと、残りのスレッドは誰にも待たれないまま動き続けます。`JoinHandle` を落としても、スレッドは止まらないからです。そこで次の例のように、最初の失敗を覚えておいたうえで、残りのスレッドもすべて `join` します。

<!-- standalone -->
```rust
use std::thread;

fn main() {
    let inputs = ["10", "x", "30", "y"];
    let handles: Vec<_> = inputs
        .iter()
        .map(|s| {
            let s = s.to_string();
            thread::spawn(move || s.parse::<u32>())
        })
        .collect();

    let mut sum = 0;
    let mut first_failure = None;
    for (index, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok(n)) => sum += n,
            Ok(Err(e)) => {
                // 最初の失敗だけを残し、残りの join は続ける
                first_failure.get_or_insert((index, e));
            }
            Err(_) => println!("worker {index} panicked"),
        }
    }
    match first_failure {
        Some((index, e)) => println!("失敗: index={index} {e}"),
        None => println!("sum = {sum}"),
    }
}
```

`get_or_insert` は、まだ何も入っていないときだけ値を入れるので、最初の失敗だけが残ります。その後も `for` は止まらずに、すべてのハンドルを `join` し続けます。

配布コードの `load_scoped` の場合はどうでしょうか。こちらは `collect` が最初の `Err` で止まってしまいます。しかし第3節で見たとおり、`thread::scope` は閉じる前に残りのスレッドを必ず `join` するので、同じ保証が自動的に得られます。

今回の契約は、一つでも失敗したら、部分的な結果を成功として返さない、というものです。テストの `first_failure_in_input_order` は、2番目（存在しないファイル）と4番目（不正な行を含むファイル）の両方が失敗するときに、先に並んでいる2番目の失敗が返ることを確かめています。どのスレッドが先に終わったかには関係なく、いつも同じ失敗が返る、ということです。

## 10. Python・Rubyのスレッドとの違い

ここで少し視点を変えて、PythonやRubyのスレッドと比べてみます。両言語にもスレッドはありますが、事情がだいぶ違います。PythonとRubyの標準的な実装（CPython、CRuby）には、インタプリタ全体に一つのロックがあり、それぞれGIL、GVLと呼ばれています。そのため、スレッドを増やしても、Pythonのコードを同時に実行しているのは一本だけです。その代わり、リストへの `append` のような単一の操作は、途中で割り込まれることがありません。

<!-- compare -->
```python
import threading

count = 0
lock = threading.Lock()

def work() -> None:
    global count
    for _ in range(10_000):
        with lock:  # ロックで守る値と、ロックそのものは別の変数
            count += 1

threads = [threading.Thread(target=work) for _ in range(4)]
for t in threads:
    t.start()
for t in threads:
    t.join()
print(count)
```

この例では `with lock` で守っていますが、もし書き忘れたらどうなるでしょうか。`count += 1` は、読み込み・加算・書き込みという三つの操作からできているので、GILがあってもロックなしでは値が失われることがありえます。それなのに、`with lock` を書き忘れても、Pythonは何も教えてくれません。さらに CPython 3.13 からは、GILを外したビルドも選べるようになっていて、この差はいっそう大きくなっていきます。

Rubyでは、スレッドと Queue を組み合わせることで、第7節のチャネルと同じ形を書けます。

<!-- compare -->
```ruby
queue = Queue.new
threads = ["INFO|a\nERROR|b", "WARN|c"].each_with_index.map do |text, index|
  Thread.new { queue << [index, text.lines.size] }
end
threads.each(&:join)
results = []
results << queue.pop until queue.empty?
p results.sort
```

これに対してRustには、GILに当たるものがありません。スレッドは本当に同時に動きます。その代わりに、同時に動いても安全かどうかを、`Send` と `Sync` で前もって検査しているのです。

## 11. 型が防ぐもの、防がないもの

ここまで見てきたことを、冒頭で予告した線引きの観点からまとめておきます。Rustが型で防いでいるのは、データ競合です。同期のないまま同じメモリに同時にアクセスするコードは、`unsafe` を使わない限り書けません。けれども、次のような誤りは型では防げません。

- 第6節で見たデッドロック。
- 確認してから実行するまでの間に、ほかのスレッドが割り込んでしまうこと（check-then-act）。
- 結果の順序を前提にしてしまうこと。第7節で並べ直しを忘れた場合がこれに当たる。

このうち二つ目の check-then-act を、在庫の確保を例にして見てみます。

<!-- standalone -->
```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let stock = Mutex::new(1); // 在庫 1 個

    thread::scope(|s| {
        for name in ["A", "B"] {
            let stock = &stock;
            s.spawn(move || {
                // 確認と更新を一つのロックの中で行う。
                // 「lock して確認 → unlock → lock して減らす」と分けると、
                // 二人とも在庫ありと判断して、在庫が -1 になりうる
                let mut n = stock.lock().unwrap();
                if *n > 0 {
                    *n -= 1;
                    println!("{name}: 確保");
                } else {
                    println!("{name}: 在庫なし");
                }
            });
        }
    });
    println!("残り {}", stock.lock().unwrap());
}
```

在庫は1個しかないので、AとBのどちらか一人だけが確保できるはずです。この例では、確認と更新を一つのロックの中で行っているので、その約束が守られます。ところが、コメントにあるように「ロックして確認し、ロックを外し、もう一度ロックして減らす」と二回に分けて書いてしまうと、二人とも在庫ありと判断して、在庫が -1 になる可能性が出てきます。しかも、ロックを二回に分けても、コンパイルは通ってしまいます。それぞれのアクセスは、正しく同期されているからです。ロックの範囲が「意味のある一まとまりの操作」をきちんと覆っているかどうかは、型ではなく、設計の問題として人が決めることになります。

## 12. 配布コードを読む

ここからは、今回学んだことが配布コードの中でどう使われているかを見ていきます。完成例は [solutions/reference/src/batch.rs](../solutions/reference/src/batch.rs) にあります。第8回の `logsum` に、`batch` module と `--mode` 引数が加わりました。`batch` には読み込みの方式が三つ用意されていて、それぞれの違いは次の表のとおりです。

![配布コードを読むの表（列：関数・方式・結果の順序・失敗の扱い）](figures/tables/table-05.png)

三つの関数は、どれも `Result<Vec<Parsed>, _>` を返します。そのため、`app::merge` と `app::report` は第8回のまま変える必要がありません。第8回で読み込みと出力を分けておいたことが、ここで効いてくるわけです。テスト `cli_modes_print_same_report` は、三つのモードで標準出力が一致することを、バイナリの外から確かめています。

`app.rs` の中では、次のように `--mode` の値で分岐しています。

```rust
pub fn load_all(args: &Args) -> anyhow::Result<Vec<Parsed>> {
    match args.mode {
        Mode::Sequential => load_sequential(args),
        // 並行版は LoadError を返す。anyhow の文脈を付けて、順次版と同じ型にそろえる
        Mode::Scoped => load_scoped(&args.paths, args.policy()).context("集計に失敗しました"),
        Mode::Rayon => load_rayon(&args.paths, args.policy()).context("集計に失敗しました"),
    }
}
```

並行版の二つは `LoadError` を返すので、`anyhow` の文脈を付けて、順次版と同じ型にそろえています。

この配布コードを書くときにも、陥りやすい誤りがあります。`load_scoped` でよくある誤りは、`map` の中で `spawn` と `join` を続けて書いてしまうことです。`.map(|path| scope.spawn(..).join())` と書くと、第2節で見たとおり、一つ起動して終わるまで待つことの繰り返しになり、結果は正しいまま逐次処理と同じになってしまいます。この誤りはテストでは見つけられないので、レビューで確かめることになります。

`load_rayon` でよくある誤りは、結果を `Mutex<Vec<_>>` に `push` して集めようとすることです。この書き方でもコンパイルは通りますし、件数も合います。しかし、並ぶ順序がスレッドの終わった順になってしまいます。こちらはテスト `rayon_keeps_input_order` が見つけてくれます。

実際に動かすときは、次のコマンドを使います。一行目は `--mode rayon` での集計、二行目は動作例の一つです。

```sh
cargo run --locked --manifest-path lectures/09-concurrency/examples/demo/Cargo.toml -- shared/data/sample.log --mode rayon
cargo run --locked --manifest-path lectures/09-concurrency/examples/demo/Cargo.toml --bin rayon_paths
```

一行目の出力は、`--mode` をどれに変えても同じになります。

```text
files=1 INFO=2 WARN=1 ERROR=1 rejected=0
   1 再試行
   1 接続失敗
```

動作例には、本文の節に対応する実行プログラムが五つ用意してあります。どの節と対応しているかは、次の表のとおりです。

![配布コードを読むの表（列：プログラム・対応する節・内容）](figures/tables/table-06.png)

表で参照しているもの：[scoped](../examples/demo/src/bin/scoped.rs)、[rc_vs_arc](../examples/demo/src/bin/rc_vs_arc.rs)、[atomic_rwlock](../examples/demo/src/bin/atomic_rwlock.rs)、[worker_pool](../examples/demo/src/bin/worker_pool.rs)、[rayon_paths](../examples/demo/src/bin/rayon_paths.rs)

## 13. テストは何を確かめているか

配布コードの中身を読んだので、次はそれを確かめるテストのほうを見ておきます。[requirements.rs](../solutions/reference/tests/requirements.rs) に入っている10件のテストは、それぞれ違う種類の誤実装を見つけられるように選んであります。入力に使うのは `tests/fixtures/` の三つのファイルで、`app.log` には6件、`second.log` には2件、`broken.log` には2件と不正な1行が入っています。

![テストは何を確かめているかの表（列：テスト名・期待する振る舞い・見つけたい誤実装・段階）](figures/tables/table-07.png)

ただし、テストで確かめられるのは結果の値だけだ、ということは意識しておく必要があります。本当に並行に動いたかどうかや、ロックの範囲が十分に狭いかどうかは、テストからは見えません。第12節で、テストでは見つけられない誤りがあると述べたのもこのためです。こうした点は、コードを読んで説明する項目として、提出物に含めてもらいます。

## 14. 演習・事後課題・設計課題

テストが何を確かめていて、何を確かめていないのかがわかったところで、演習に移ります。授業内の演習は、この回の最後の[演習問題](#演習問題)にまとめてあります。今回の対象は `src/batch.rs` の `load_scoped` と `load_rayon` の二つで、`--mode` の分岐を含む `app.rs` と `cli.rs` は配布済みです。`starter` を配布した直後の状態では、`cargo check` は成功し、`cargo test --test requirements` は0件成功・6件失敗・4件保留になります。失敗しているのは未実装の `todo!` があるためで、配布の時点で意図したとおりの状態です。前回までの回帰テストは、すべて成功します。最初は次のように、テストを一件ずつ動かしながら進めるとよいでしょう。

```sh
cd lectures/09-concurrency/exercises/starter
cargo test --locked --test requirements scoped_keeps_input_order
```

演習に入る前に、診断例にも目を通しておきます。診断例は四つあり、どれも本文の中ですでに名前を挙げたものです。各ファイルの先頭のコメントに答えが書いてあるので、まずどのエラーになるかを予測して書き留め、それからファイルを開いて答え合わせをします。

![演習・事後課題・設計課題の表（列：ファイル・規則）](figures/tables/table-08.png)

表で参照しているもの：[rejected.rs](../examples/diagnostics/rejected.rs)、[refcell_shared.rs](../examples/diagnostics/refcell_shared.rs)、[spawn_borrow.rs](../examples/diagnostics/spawn_borrow.rs)、[moved_twice.rs](../examples/diagnostics/moved_twice.rs)

予測を書いたら、次のコマンドで四つのファイルをまとめてコンパイルし、それぞれの最初のエラー行を表示して照らし合わせます。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

授業の後に取り組む事後課題では、残りの4件のテストを通したうえで、三つ目の方式としてチャネル版を加えます。`thread::scope` の中で第7節の `mpsc` を使い、各スレッドが `(入力の位置, 結果)` を送り、受信側でそれを入力の順に並べ直す、という形です。詳しくは [事後課題](../assignments/homework.md) にあります。

設計課題では、同時に動くスレッドの数に上限を設けるための `--jobs N` を設計します。第8節で触れた、ファイルの数だけスレッドが立ってしまう問題への答えを考えるものです。今回は要求と受け入れ条件だけが与えられ、関数のシグネチャもテストも自分で決めることになります。手順は [設計課題の説明](#設計課題) にあります。

## 15. まとめと次回

最後に、今回の内容を振り返っておきます。要点は次の三つです。

- スレッドへ値を渡すのは所有権の移動。借用を渡したいときは `thread::scope`。
- `Send` は「移せる」、`Sync` は「共有参照を渡せる」。`Rc` と `RefCell` は単一スレッド用で、複数スレッドでは `Arc` と `Mutex`（またはアトミック）を使う。
- 型が防ぐのはデータ競合まで。ロックの順番、ロックの範囲、結果の順序は設計で守る。

一方で、今回は扱わなかったものもあります。`Condvar`、`Barrier`、`OnceLock` と `LazyLock`、メモリ順序（`Ordering`）の詳しい規則、ロックを使わないデータ構造などは、発展編で扱う内容です。

次回は非同期処理を扱います。スレッドは一本ごとにOSの資源を使うので、数千の接続を待つような場面には向いていません。`async` と `await` は、少ないスレッドで多くの待ちをさばくための仕組みです。`logsum` には `--timeout-ms` を加え、遅い入力をいつまでも待ち続けないような読み込みを、tokio を使って書きます。そのとき使う `tokio::spawn` にも、今回の `thread::spawn` と同じ `Send + 'static` の条件が付いていることに気付くはずです。

## 一次資料

- [The Rust Programming Language 16. Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)：スレッド、チャネル、`Mutex`、`Send` と `Sync`。
- [std::thread::scope](https://doc.rust-lang.org/std/thread/fn.scope.html)：借用を渡せるスコープ付きスレッド。
- [std::marker::Sync](https://doc.rust-lang.org/std/marker/trait.Sync.html)：`T: Sync` と `&T: Send` の関係。
- [std::sync::Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html)：ロックと汚染（poisoning）。
- [std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html)：`channel` と `sync_channel`。
- [The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)：二つの trait の正式な意味。
- [rayon 1.12.0](https://docs.rs/rayon/1.12.0/rayon/)：`par_iter`、`ThreadPoolBuilder`、順序の保証。
- [Rust Atomics and Locks（Mara Bos）](https://marabos.nl/atomics/)：メモリ順序とロックの実装を扱う、発展編向けの資料。

## 演習問題

`logsum` の複数ファイルの読み込みを並行にする。`thread::scope` でファイルごとにスレッドを立てる版と、rayon の `par_iter` で書く版を作り、`--mode` で順次版と切り替えて同じ出力になることを確かめる。

### 実装の契約

`src` の他のmoduleは第8回の完成例と同じで、`--mode` 引数（`cli.rs`）と分岐（`app::load_all`）は配布済み。自分の第8回の解答を使ってもよい。対象は `src/batch.rs` の二つの関数で、`Cargo.toml` には `rayon = "=1.12.0"` が加わっている。

#### load_scoped

`thread::scope` の中で、`paths` の各要素について `scope.spawn` を先にすべて呼んでから、入力順に `join` する。`paths` は借用のまま渡し、`clone` しない。`join` の `Err`（panic）は `resume_unwind` で伝え直し、結果は `Result<Vec<_>, _>` へ `collect` する。

#### load_rayon

`paths.par_iter().map(..).collect()` で書く。`for_each` と `Mutex<Vec<_>>` で集めない。結果は入力順、失敗は入力順で最初のものを返す。

### 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. 本文のテストの対応表を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

### 設計課題

`logsum` に、同時に動かすスレッドの数の上限 `--jobs N` を加える。今の `load_scoped` はファイルの数だけスレッドを立て、`load_rayon` は論理CPUの数のプールを使う。どちらも利用者が上限を決められない。

#### 要求

- `--jobs N` を `--mode scoped` と `--mode rayon` の両方で有効にする。`N` は1以上。省略したときの振る舞いは今と同じにする。
- 上限があっても、結果は入力順、失敗は入力順で最初のものを報告する。
- `--jobs 0` は使い方の誤り（終了コード2）として、ファイルを読む前に断る。
- `--mode sequential` と `--jobs` を同時に指定したときの振る舞いは自分で決め、READMEに書く。

関数のシグネチャ、`N` をどの型で持つか、上限の実現方法（`chunks` で区切って順に `scope` を回す、ワーカー数を固定してチャネルで配る、rayon の `ThreadPoolBuilder` で専用のプールを作る、など）は自分で決める。

#### 受け入れ条件

[design/acceptance.rs](../exercises/design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストはバイナリを外から起動して、標準出力・標準エラー・終了コードだけを確かめる。

```sh
cd lectures/09-concurrency/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

![受け入れ条件の表（列：テスト・確かめる振る舞い）](figures/tables/table-09.png)

加えて、自分で決めたシグネチャに対する単体テストか統合テストを二つ以上書く。そのうち一つは、上限が実際に守られていることを確かめるものにする（たとえば、同時に動いている数を `AtomicUsize` で数え、その最大値が `N` 以下であることを確かめる）。

#### 提出物

- 実装と、受け入れテスト5件・自作テスト2件以上の実行結果。
- 設計メモ（A4一枚程度）：上限の実現方法を二つ以上比べ、選んだ理由。比べる観点は、スレッドの起動回数、遅いファイルが一つあるときの待ち方、`Send`・`'static` の条件、`--mode` ごとのコードの重複。

#### 評価の観点

![評価の観点の表（列：観点・配点・基準）](figures/tables/table-10.png)

### 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
