# 第12回 講義テキスト：AI生成コードの検証とデバッグ

授業時間: 120分 / Rust edition 2024 / rustc 1.100.1

## この回で学ぶこと

第11回では、`logsum --fail-on LEVEL` の要求を Manifest と ADR にまとめ、受け入れテストを書いて sha256 で凍結しました。今回は、その契約には手を付けずに、AIから受け取ったものを検証していきます。受け取るものは二種類あります。

- 第11回の starter に当てる三つの提案（差分のファイル）。どれも「`--fail-on` を実装しました」という説明が付いています。
- AIが書いた `gate.rs` を含む starter。単体テストは通りますが、凍結した契約の一件が落ちます。

今回の問いは、「生成物の説明に頼らずに、何を根拠に正しさを判断するか」です。説明がどれほど流暢でも、コンパイルが通っても、AIが付けてきたテストが通っても、それだけでは要求を満たした証拠にはなりません。証拠になるのは、要求から独立して書いた契約を、どの版のコードに対して、どのコマンドで実行し、何が起きたのか、という記録です。

授業はおおよそ次の表の時間配分で進めます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- AIの説明・自分の推測・実行して観察したこと・再現できる証拠を分けて書ける。
- 差分を starter に当て、凍結した契約を `--include-ignored` まで含めて実行し、提案ごとに採否を判断できる。
- テストが落ちたときに、失敗の出力・テスト名の絞り込み・`RUST_BACKTRACE`・`dbg!` を使って原因に近づける。
- 失敗する入力を、失敗したまま小さくし、最小の反例を回帰テストとして凍結した契約とは別のファイルに置ける。
- テストも Clippy も通る提案から、差分を読んで残る問題を見つけられる。
- CI と手元の実行結果を、実行した範囲より強く言わずに報告できる。

## 1. 説明・推測・観察・証拠を分ける

AIの提案には、たいてい説明が付いてきます。たとえば、「`--fail-on` を実装しました。テストも通ります。読み飛ばした行も安全側に倒して数えるようにしました」という具合です。一見すると一続きの報告ですが、この文の中には、性質の違う主張が混ざっています。主張を種類ごとに分けると、次の表のようになります。

![説明・推測・観察・証拠を分けるの表（列：種類・例・根拠になるか）](figures/tables/table-02.png)

説明を受け取ったら、まず「この文は、どの観察から言えることなのか」を考えます。たとえば「テストも通ります」という文は、どのテストを、どの版に対して、`--include-ignored` を付けて実行したのかがわからなければ、観察とは呼べません。AIが本当にテストを実行していた場合でも、その環境と手元の環境が同じだとは限りません。ですから、自分で実行して、観察に変える必要があります。

ここで、よくある誤解に触れておきます。それは、AIの説明が具体的で筋が通っていれば、内容も正しいと思い込むことです。説明の流暢さは、言語モデルがもともと得意とする性質そのものです。「安全側に倒して数える」という説明は、筋が通っているように聞こえます。けれども、第11回の ADR-0001 は、読み飛ばした行は数えないと決めていました。説明の筋が通っていることと、要求に合っていることとは、別の問題なのです。

では、要求に合っているかどうかは、どう確かめればよいのでしょうか。第11回で見た考え方を、もう一度図にしておきます。

![実装と期待値を、同じ誤りから作らない。要求と不変条件：利用者の問題から基準を作る。実装候補と受け入れテスト：独立して作り、照合する。採否の判断：反例、差分、未確認条件を記録](figures/independent-verification.png)

図1：実装と期待値を、同じ誤りから作らない。

図1のように、実装の候補と受け入れテストとを独立に作り、両者を照合して採否を決めます。そのうえで、反例、差分、まだ確かめていない条件を記録します。

一方で、推測にも役割があります。ただし推測は、調べる方向を決めるためのものであって、結論に使うものではありません。「たぶん `==` のせいだ」と思ったら、それを確かめるための最小の入力を作り、実行して観察に変えます。第9節で扱う「反例を小さくする」は、推測を観察に変えるための手順の一つです。

## 2. 受け取ったもの：三つの提案と一つの実装

説明と証拠を分ける考え方を押さえたところで、今回検証する題材を具体的に見ていきます。題材は、[examples/proposals](../examples/proposals) にある三つの差分と、[exercises/starter](../exercises/starter) の `gate.rs` です。差分はどれも、第11回の starter、つまり `gate.rs` がまだ `todo!` のままの状態に当てる形で作ってあります。三つの提案がどのファイルを変え、AIがどう説明しているかを表にまとめます。

![受け取ったもの：三つの提案と一つの実装の表（列：名前・変更するファイル・AIの説明（要約））](figures/tables/table-03.png)

表で参照しているもの：[exit-early](../examples/proposals/exit-early.diff)、[count-rejected](../examples/proposals/count-rejected.diff)、[extra-clone](../examples/proposals/extra-clone.diff)

三つの提案はいずれも、`count_at_least` の中身については `>=` を使って正しく書いています。違いがあるのは、その周りの判断のほうです。どれもコンパイルは通りますし、第11回の授業内の六件のテストのうち何件かは成功します。

差分は、unified diff という形式で書かれています。`---` と `+++` で始まる行が対象のファイルを、`@@` で始まる行が変更の位置を表し、`-` で始まる行が消える行、`+` で始まる行が加わる行です。Git の `git diff` が出力するのと同じ形式なので、Python・Ruby・Java のプロジェクトでレビューをしてきた人なら、見慣れた形のはずです。

差分を当てるには、まず starter の複製を作り、その中で `patch` を使います。

```sh
cp -r ../11-ai-specification-and-delegation/exercises/starter /tmp/exit-early
cd /tmp/exit-early
rm -rf target
patch -p1 --dry-run -i "$OLDPWD/examples/proposals/exit-early.diff"   # 当たるかだけ試す
patch -p1 -i "$OLDPWD/examples/proposals/exit-early.diff"
```

`-p1` は、差分に書かれたパスの先頭にある `a/` と `b/` を、一段取り除くための指定です。Git の管理下であれば、`git apply --check` と `git apply` でも同じことができます。いきなり当てるのではなく、`--dry-run` で当たることを確かめてから当てるようにすると、途中まで当たった中途半端な状態を避けられます。

また、提案ごとに別々の複製を作っているのは、提案どうしが混ざらないようにするためです。`target` を消しておくのも同じ理由からです。Cargo の `target` ディレクトリを複数の複製で共有してしまうと、ある複製のビルド結果が、別の複製のテストに使われることがあります。そうなると、観察したつもりの結果が、実は別の提案の結果だった、ということになりかねません。この教材の検証スクリプトでも、実際にこの混同が起きたことがあり、それ以来、提案ごとに別の `CARGO_TARGET_DIR` を使うように直しています。

ここにも、よくある誤解があります。それは、差分が小さければレビューも簡単だと思い込むことです。たとえば exit-early の差分は十行にも満たないのですが、変えているのは「出力してから判定する」という、ADR-0001 の中心にある決定です。差分の大きさと、変えている判断の大きさとは、比例しないのです。

## 3. 採用の前に、契約を全件実行する

差分を当てたら、次は第11回で決めた採用の手順に従って、凍結した契約を `--include-ignored` 付きで全件実行します。

```sh
cargo test --locked --test requirements -- --include-ignored
```

三つの提案それぞれについて、この実行結果をまとめると次のようになります。実行した環境は rustc 1.100.1、Linux x86_64 です。

![採用の前に、契約を全件実行するの表（列：提案・結果・失敗したテスト）](figures/tables/table-04.png)

ここで、もし `--include-ignored` を付けなかったらどうなっていたかを考えてみます。count-rejected で落ちている `skipped_lines_never_count` は、第11回で事後課題に回した、`#[ignore]` の付いたテストです。そのため、`--include-ignored` を付けずに実行すると、count-rejected は授業内の六件をすべて通してしまいます。その時点での「テストは通りました」という報告は、嘘ではありません。けれども、契約の十件のうち六件しか実行していないので、「契約を満たした」とまでは言えないのです。

Cargo のテストランナーには、`#[ignore]` の付いたテストの扱いを変える指定が二つあります。両者の違いを表にしておきます。

![採用の前に、契約を全件実行するの表（列：指定・実行するテスト）](figures/tables/table-05.png)

`--ignored` だけを指定して実行し、それが成功したとしても、残りのテストは実行されていません。採用の判断に使うのは、全件を実行する `--include-ignored` のほうです。

この全件実行の結果から、exit-early と count-rejected は不採用と決められます。凍結した契約が落ちる提案は、その説明にどれほど説得力があっても、採用しません。理由は単純で、契約は要求から独立して書いたものだからです。提案が契約に合わないのであれば、変えるべきは提案の側です。

とはいえ、契約のほうが間違っている可能性も、考えておく必要はあります。テストが要求を誤って表しているのであれば、直すべきはテストです。ただし、その判断は、提案を採用したいという動機から行うのではなく、要求に立ち戻って行います。第13回では、実際に ADR に基づいて契約を一度改訂しますが、そのときには改訂の理由と、以前の sha256 を残します。

## 4. exit-early：出力の前に終了する提案

ここからは、三つの提案を一つずつ詳しく見ていきます。最初は exit-early です。その差分の中心は、`app.rs` の数行です。

```rust
pub fn run(args: &Args, out: &mut dyn Write) -> anyhow::Result<Verdict> {
    let parsed = merge(load_all(args)?);
    // 提案：基準を超えたら、その場で終了コード3で終わる。
    let verdict = judge(&parsed, args.fail_on.map(Level::from));
    if let Verdict::Fail { level, count } = verdict {
        eprintln!("logsum: {} 以上の記録が {count} 件あります", level.label());
        std::process::exit(3);
    }
    report(args, &parsed, out)?;
    Ok(verdict)
}
```

基準を超えた時点で、標準エラーに理由を書き、その場で `std::process::exit(3)` を呼んでいます。この提案を当てて契約を実行すると、`fail_on_error_exits_3_after_full_report` が次のように失敗します。

```text
---- fail_on_error_exits_3_after_full_report stdout ----

thread 'fail_on_error_exits_3_after_full_report' panicked at tests/requirements.rs:41:5:
assertion `left == right` failed
  left: ""
 right: "files=1 INFO=1 WARN=2 ERROR=3 rejected=0\n   2 再試行します\n   2 接続できません\n   1 容量が不足しています\n"
```

`left` が空文字列になっているので、標準出力には何も出ていないことがわかります。終了コード3と標準エラーの行は正しく出ているので、CI のジョブとしては期待どおり失敗します。足りないのは、なぜ失敗したのかを確かめるためのレポートです。第11回の Manifest で、結果を出力したあとで判定する、と受け入れ条件に書いたのは、まさにこの状況を避けるためでした。

この提案には、もう一つ問題があります。第11回の第4節でも触れたとおり、`std::process::exit` はその場でプロセスを終わらせてしまい、呼び出し元のスタックにある値のデストラクタ（`Drop`）を実行しません。たとえば標準出力を `BufWriter` で包んでいた場合、バッファに残っていた出力は書き出されずに消えてしまいます。そのことを確かめる例を見てみます。

<!-- standalone -->
```rust
use std::io::{BufWriter, Write};

struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        // process::exit で終わると、この行は実行されない
        println!("{} を片付けました", self.0);
    }
}

fn finish(early: bool) {
    let _guard = Guard("一時ファイル");
    let mut out = BufWriter::new(std::io::stdout());
    writeln!(out, "集計結果：ERROR=1").expect("バッファへの書き込み");
    if early {
        // バッファの中身も、_guard の後始末も捨てて終わる
        std::process::exit(0);
    }
    out.flush().expect("標準出力への書き込み");
}

fn main() {
    finish(false); // 「集計結果」と「片付けました」の両方が出る
    finish(true); // どちらも出ない
}
```

この例を実行すると、出力されるのは一回目の呼び出しの二行だけです。二回目の呼び出しでは、`writeln!` で書いた行はバッファに入ったまま、`Guard` の `drop` も呼ばれずに、プロセスが終わってしまいます。`std::process::exit` の公式の説明にも、現在のスタックやほかのスレッドのデストラクタは実行されない、と書かれています。

これに対して logsum の完成例は、`main` が `ExitCode` を返す形にしています。`main` から戻るときには、すべてのデストラクタが通常どおり実行され、標準出力のロックも解放されます。終了コードを変えたいだけなら、`process::exit` を使うのではなく、`main` の戻り値で表すのが Rust の標準的な形です。

完成例とexit-earlyの提案とで、終了までに何が起きるのかを図で並べてみます。

![mainからExitCodeを返す形では、レポートを出力した後、スコープの終わりでBufWriterが書き出され、Guardのdropも実行されてから、終了コード3で終わる。exit-earlyの提案のようにその場でprocess::exit(3)を呼ぶと、レポートを出力せず、バッファの中身もdropも捨てられ、標準出力が空のまま終了コード3で終わる。](figures/return-vs-exit.png)

図2：終了コードを変えたいだけなら `main` から返す。`process::exit` は呼び出し元へ戻らず、後始末を飛ばす。

この「その場で終わらせる関数は後始末を飛ばす」という性質は、Rust に限ったものではありません。Javaの例を見てみます。

<!-- compare -->
```java
public class Main {
    // Java の System.exit も、実行中の try の finally を実行せずにプロセスを終える
    public static void main(String[] args) {
        try {
            System.out.println("集計結果：ERROR=1");
            System.out.flush();
            if (args.length == 0) {
                System.exit(0);
            }
        } finally {
            System.out.println("finally に来ました"); // System.exit の後は表示されない
        }
    }
}
```

Java の `System.exit` は、実行中の `try` の `finally` を飛ばしてしまいます。Python の `os._exit` も、`finally` もバッファの書き出しも行わずに終わります（`sys.exit` のほうは例外を投げるので、`finally` は動きます）。Ruby の `exit!` も `ensure` を実行しません。どの言語でも、「プロセスをその場で終わらせる」関数は、後始末を飛ばす代わりに、速く確実に終わる、という同じ取引をしているのです。

ここで、よくある誤解に触れておきます。それは、`process::exit` は `return` の強い版だと思い込むことです。`return` は呼び出し元へ戻り、スコープの終わりで値を片付けます。それに対して `process::exit` は、呼び出し元へ戻りません。戻らないので、呼び出し元がその後で行うはずだった出力も片付けも、起こらないのです。このことは型の上でも表れていて、`process::exit` の戻り値の型は `!`（never）、つまり「この関数は戻ってこない」ことを表す型になっています。

## 5. count-rejected：決定を書き換える提案

二つ目の提案、count-rejected の差分は、`judge` のたった一行です。

```rust
// 提案：読み飛ばした行は内容が壊れているので、安全側に倒して基準を超えたものとして数える。
match count_at_least(&parsed.records, level) + parsed.rejected.len() {
    0 => Verdict::Pass,
    count => Verdict::Fail { level, count },
}
```

読み飛ばした行の数を、基準を超えた記録の件数に足しています。これに対して、契約の `skipped_lines_never_count` は、`junk.log` を `--skip --fail-on error` で集計し、終了コード0を期待しています。`junk.log` は、一行目が正しい INFO で、二・三行目が本文に ERROR と書かれた不正な行になっているファイルです。この提案を当てると、終了コードは3になります。

```text
assertion `left == right` failed
  left: Some(3)
 right: Some(0)
```

この提案の問題は、コードの書き間違いというより、判断の書き換えにあります。第11回の ADR-0001 は、読み飛ばした行を数えないと決めていました。その理由は二つありました。読み飛ばした行はレベルが確定していないこと、そして、壊れた行で処理を止めたい利用者には、既定の `--stop`（終了コード1）がすでに用意されていることです。count-rejected は、「壊れた行が多いほど失敗しやすくなる」という、Manifest のどこにも書いていない別の基準を持ち込んでいるのです。

AIの説明にあった「安全側に倒す」という言葉には、注意が必要です。何が安全かは、誰にとっての安全かによって変わります。ERROR を見落とさないことを優先する利用者にとっては、これは安全かもしれません。しかし、`--skip` を使って、壊れた行があることを承知のうえで読み飛ばしている利用者にとっては、理由のわからないジョブの失敗になります。どちらを優先するかを決めたのが ADR であり、AIの提案がその決定を黙って書き換えることは認めません。

もちろん、提案の考え方そのものに価値があると感じることもあるでしょう。その場合は、提案を採用するのではなく、Manifest か ADR の見直しとして扱います。たとえば、利用者から「読み飛ばした行の数で失敗させるオプションが欲しい」という要求が出てきたのであれば、それは新しい Manifest の候補になります。既存の決定とは別の受け入れ条件と、別のテストを持つ、別の変更として扱うのです。

ここにも、よくある誤解があります。それは、テストを一件だけ落とす提案は「ほぼ正しい」と思い込むことです。落ちた一件が設計の中心にある決定を表しているのであれば、その提案は決定を一つ覆していることになります。判断の基準にすべきなのは、失敗したテストの件数ではなく、失敗したテストが何を守っていたのか、という点です。

## 6. extra-clone：テストも Lint も通る提案

三つ目の提案、extra-clone は、前の二つとは性質が違います。凍結した契約の十件を、すべて通すのです。Clippy も、既定の設定（`-D warnings`）では何も指摘しません。問題の部分は次のとおりです。

```rust
pub fn count_at_least(records: &[Record], minimum: Level) -> usize {
    // 提案：元の記録を変えないよう、複製してから数える。
    let records: Vec<Record> = records.to_vec();
    records
        .iter()
        .filter(|record| record.level >= minimum)
        .count()
}
```

`records.to_vec()` は、スライスの要素をすべて複製した新しい `Vec` を作ります。`Record` は `String` のメッセージを持っているので、記録の件数だけ、文字列の領域も新しく確保されることになります。しかし、件数を数えるだけなら、複製はまったく要りません。

AIの説明は、「元の記録を変えないよう」複製する、というものでした。けれども、引数の型は `&[Record]`、つまり共有参照のスライスです。第3回で学んだ借用規則により、共有参照を通して要素を書き換えることはできません。元の記録が変わらないことは、すでに型が保証しているのです。この複製は、その保証を二重にしているだけで、何も守っていません。二つの書き方を並べて比べてみます。

<!-- standalone -->
```rust
#[derive(Clone, Debug)]
struct Record {
    level: u8,
    message: String,
}

fn count_borrowed(records: &[Record], minimum: u8) -> usize {
    records.iter().filter(|r| r.level >= minimum).count()
}

fn count_copied(records: &[Record], minimum: u8) -> usize {
    let copy: Vec<Record> = records.to_vec(); // 全件とメッセージを複製する
    // 複製は別の領域にある。元のスライスとは先頭のアドレスが違う
    assert_ne!(copy.as_ptr(), records.as_ptr());
    copy.iter().filter(|r| r.level >= minimum).count()
}

fn main() {
    let records: Vec<Record> = (0..1000)
        .map(|i| Record { level: (i % 3) as u8, message: format!("記録{i}") })
        .collect();
    // 結果は同じ。違いは、二つ目が千件分の Record と String を確保すること
    assert_eq!(count_borrowed(&records, 2), count_copied(&records, 2));
    let bytes: usize = records.iter().map(|r| r.message.len()).sum();
    println!("件数={} メッセージの合計={bytes}バイト", count_borrowed(&records, 2));
}
```

二つの関数は同じ値を返します。テストは値を確かめるものなので、どちらの関数も合格します。違いは、二つ目の関数が、呼ばれるたびに千件分の `Record` と `String` を確保しては捨てている、という点です。`logsum` の判定は一回しか呼ばれないので、実際の影響は小さいでしょう。それでも、この差分を採用すれば、「借用で足りるところで複製する」という書き方がコードベースに一つ増えます。そして次にそのコードを読む人やAIが、それを手本にしてしまいます。

では、Lint はなぜこれを見つけてくれないのでしょうか。Clippy にも `redundant_clone` という Lint はありますが、既定では有効になっていない分類（nursery）に置かれています。仮に有効にしたとしても、`to_vec` で作った複製をその場で読むだけのこの形は、検出の対象外です。Lint は「よくある誤り」の型を見つけるための道具であって、「この複製は本当に要るのか」という設計の判断まではしてくれません。

この提案の扱いとしては、不採用ではなく、「修正を求めて再提出してもらう」のが妥当でしょう。`to_vec` の行を消すだけで、テストを通したまま問題がなくなるからです。第13回で扱うレビューの判定でいえば、Request Changes にあたります。

ここで、よくある誤解に触れておきます。それは、テストと Lint がすべて通れば、レビューで見るべきものはもう残っていないと思い込むことです。テストは決めておいた振る舞いを、Lint は決まった型の誤りを確かめるものです。「なぜこの行があるのか」を説明できない行は、そのどちらにも引っかかりません。差分を一行ずつ読み、各行の理由を説明できるかどうかを確かめる作業は、自動化をすべて済ませた後にも残るのです。

ここまで見てきた三つの提案の問題を、図にまとめておきます。

![候補の問題を、同じ採点へ潰さない。exit-early：出力の前に終了し、契約を破る。count-rejected：ADR-0001の決定を、別の基準へ書き換える。extra-clone：テストもClippyも通る。差分を読んで見つける](figures/review-three-proposals.png)

図3：候補の問題を、同じ採点へ潰さない。

図3のとおり、三つの提案の問題は、それぞれ種類が違います。一つは契約を破り、一つは決定を書き換え、一つは契約を満たしたまま余計なことをしています。これを同じ採点表に押し込めず、問題の種類ごとに扱うことが大切です。

## 7. 同じ誤解から、実装とテストを作らない

三つの提案とは別に、今回の starter には、AIが書いた `gate.rs` がすでに入っています。この `gate.rs` には単体テストも付いていて、`cargo test --lib` を実行するとすべて成功します。ところが、凍結した契約を実行すると一件が落ちます。なぜそんなことが起こるのか、まずは構図を図で見ておきます。

![要求を誤って読んだ一つの理解から実装とテストの両方を作ると、両者は一致してテストは通る。しかし要求とは食い違ったまま。要求から独立に書いた受け入れテストと照合すると、食い違いが見つかる。](figures/mirrored-misunderstanding.png)

図4：テストが通っても、実装と同じ誤解から書いたテストなら何も確かめていない。照合先は要求から書いた契約。

図4が示しているのは、要求を誤って読んだ一つの理解から実装とテストの両方を作ると、両者は一致してしまう、ということです。実際の `gate.rs` を見てみましょう。

```rust
pub fn count_at_least(records: &[Record], minimum: Level) -> usize {
    // AIの提案：指定したレベルの記録を数える。
    records
        .iter()
        .filter(|record| record.level == minimum)
        .count()
}
```

そして、これに付いてきたテストが次のものです。

```rust
#[test]
// AIの提案に付いてきたテスト：実装と同じ解釈（指定したレベルだけ）で期待値を書いている。
fn counts_the_given_level() {
    let p = parsed(&[Level::Info, Level::Warn, Level::Error]);
    assert_eq!(
        judge(&p, Some(Level::Warn)),
        Verdict::Fail { level: Level::Warn, count: 1 }
    );
}
```

実装は `==` で比べているので、指定したレベルの記録だけを数えます。そしてテストのほうも、「WARN を指定したら WARN の一件」を期待しています。実装とテストが同じ解釈から作られているので、両者は一致し、テストは成功します。しかし要求は「WARN 以上」であり、正しい件数は WARN と ERROR を合わせた二件です。

この誤りを見つけてくれるのが、凍結した契約の `higher_levels_also_count` です。

```rust
fn higher_levels_also_count() {
    // --fail-on warn は「WARN 以上」。app.log の ERROR 3件と WARN 2件で5件。
    let output = logsum(&["app.log", "--fail-on", "warn"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(stderr(&output).contains('5'), "{}", stderr(&output));
}
```

興味深いのは、このテストのうち、終了コードの確認は通ってしまうという点です。`==` で比べても `app.log` には WARN が二件あるので、判定は `Fail` になり、終了コードは3になります。落ちるのは件数の確認のほうで、標準エラーに `5` ではなく `2` が出てしまいます。もし契約が終了コードだけを確かめていたら、この誤りは見つかりませんでした。第11回で契約を書いたときに「件数も確かめる」と決めたことが、ここで効いてきたわけです。

同じ構図は、言語を問わず起こります。Pythonで書くと次のようになります。

<!-- compare -->
```python
# 実装と同じ解釈から書いたテストは、誤った実装にも合格する
LEVELS = {"INFO": 0, "WARN": 1, "ERROR": 2}

def count_at_least(records, minimum):
    return sum(1 for r in records if LEVELS[r] == LEVELS[minimum])  # 誤り：== で比べている

records = ["INFO", "WARN", "ERROR"]

# 実装の出力を見てから書いたテスト（実装と同じ誤解を持つ）
mirrored_ok = count_at_least(records, "WARN") == 1
# 要求（WARN 以上）から書いたテスト
spec_ok = count_at_least(records, "WARN") == 2

print(f"実装から書いたテスト: {'成功' if mirrored_ok else '失敗'}")
print(f"要求から書いたテスト: {'成功' if spec_ok else '失敗'}")
assert mirrored_ok and not spec_ok
```

Python の pytest でも、Ruby の RSpec でも、Java の JUnit でも、この構図は変わりません。テストの期待値を実装の出力から写してしまうと、テストは実装の鏡になり、実装の誤りを映していても、それに気付かせてはくれません。そしてAIに実装とテストを同時に頼むと、この鏡が一度に作られてしまいます。第11回で、受け入れテストを実装より先に、要求から書いて凍結したのは、このためでした。

とはいえ、AIが付けてきたテストを捨てる必要はありません。単体テストは、完成例の内部の設計を守るのに役立ちます。ただし、その期待値が要求のどこから来たのかを一件ずつ確かめ、要求と食い違っているものは直します。今回の演習では、`count_at_least` を直すと `counts_the_given_level` が落ちるので、期待値を要求に合わせて `count: 2` に直し、テスト名も意味に合わせて変えることになります。

ここにも、よくある誤解があります。それは、テストを増やせば増やすほど、誤りを見つけやすくなると思い込むことです。同じ誤解から作ったテストは、何件増やしても同じ誤りを見逃します。テストの価値は件数にあるのではなく、期待値が実装とは別の情報源、つまり要求から来ていることにあるのです。

## 8. テストが落ちたら、失敗の出力を読む

前の節では、契約の一件が落ちる理由を先に説明してしまいました。しかし実際の作業では、原因がわかっていない状態から始めることになります。ここからは、テストが落ちたところから原因にたどり着くまでの手順を、順に見ていきます。まずは starter で契約を実行します。

```sh
cd exercises/starter
cargo test --locked --test requirements
```

すると、次のように一件が落ちます。

```text
running 10 tests
test any_file_can_trigger ... ignored, 事後課題: --ignoredで実行
...
test higher_levels_also_count ... FAILED
...
test result: FAILED. 5 passed; 1 failed; 4 ignored; 0 measured; 0 filtered out
```

失敗の出力は、上から順に読んでいきます。まず `---- テスト名 stdout ----` という見出しで、どのテストが落ちたのかを確かめます。次に `panicked at ファイル:行:列` で、どの `assert` が失敗したのかを確かめます。最後に、`left` と `right`、あるいは `assert!` に渡したメッセージを見て、何が期待と違っていたのかを確かめます。

この手順で、`higher_levels_also_count` の失敗を読んでみます。

```text
---- higher_levels_also_count stdout ----

thread 'higher_levels_also_count' panicked at tests/requirements.rs:64:5:
logsum: WARN 以上の記録が 2 件あります
```

64行目の `assert!` には、標準エラーの内容をメッセージとして渡してあるので、実際に出た文がそのまま表示されています。このように、`assert!(条件, "{}", 値)` の形で、失敗したときに役立つ値をメッセージに入れておくと、失敗の出力だけで原因に近づけます。Python の `assert x, msg` や、JUnit の `assertTrue(msg, x)` と同じ考え方です。

原因を探っている間は、同じテストを何度も実行することになります。一件だけを繰り返し実行したいときは、テスト名で絞り込みます。絞り込みの指定と、実行されるテストの関係は次のとおりです。

![テストが落ちたら、失敗の出力を読むの表（列：コマンド・実行するテスト）](figures/tables/table-06.png)

コマンドの `--` の前に書くのは Cargo への指定で、後ろに書くのはテストのバイナリへの指定です。たとえば `--test requirements` は、「`tests/requirements.rs` のテストだけをビルドして実行する」という Cargo の指定で、`--exact` はテストランナーへの指定です。

テストが `panic` で落ちたとき、それがどこから呼ばれたのかを知りたい場合は、環境変数 `RUST_BACKTRACE=1` を付けて実行します。

```sh
RUST_BACKTRACE=1 cargo test --locked --test requirements higher
```

バックトレースは、panic した地点から呼び出し元へとさかのぼっていく関数の一覧です。ただし、今回の契約のテストは、別のプロセス、つまり `logsum` のバイナリを起動して、その結果を見ています。そのため、バックトレースに出てくるのはテストの側の関数だけで、`logsum` の中で何が起きたのかは、バックトレースからはわかりません。外から見たテストが落ちたら、次は中の関数を直接呼ぶ小さなテストへと移ることになります。それが、次の節で扱う「反例を小さくする」です。

ここで、よくある誤解に触れておきます。それは、テストが落ちたら、すぐにコードを読み始めるべきだと思い込むことです。失敗の出力には、どのテストの、どの行の、どの値が違っていたのかが、すでに書かれています。そこから推測を一つ立て、それを確かめるための最小の入力を作るほうが、コード全体を読むよりも速く原因にたどり着けます。

## 9. 反例を小さくする

前の節の最後で、外から見たテストが落ちたら、小さなテストへ移ると述べました。そのために必要なのが、小さな入力です。テストが落ちた入力が大きいと、原因の場所を絞り込みにくくなります。`app.log` は六行あり、`higher_levels_also_count` はその全体を使っています。そこで、原因を探すために、「失敗したまま、どこまで入力を小さくできるか」を試します。

![失敗する大きな入力から一要素ずつ取り除き、失敗が続けば取り除いたまま、消えれば戻す。これを繰り返すと、失敗に必要な要素だけが残る。残った入力を回帰テストにする。](figures/shrink-counterexample.png)

図5：取り除いても失敗が続く要素は原因に関係しない。最後に残った数行が、原因の場所と回帰テストの入力になる。

図5に描いたやり方は、単純です。入力から一行を取り除き、まだ失敗するかどうかを試します。失敗が続くなら、その行は原因ではないので、取り除いたままにします。失敗が消えたら、その行は原因に関わっているので、元に戻します。これを、どの行を取り除いても失敗が消える状態になるまで繰り返します。最後に残った入力が、最小の反例です。

[examples/demo/src/bin/minimize.rs](../examples/demo/src/bin/minimize.rs) は、この手順を `logsum` のライブラリに当てた例です。starter に含まれるもう一つの不具合、つまり読み飛ばした行を数えてしまう不具合を、述語として再現し、六行の入力を縮めていきます。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin minimize
```

実行すると、次のように表示されます。

```text
6 行 -> 1 行: ["この行は壊れている"]
```

六行のうち、壊れた一行だけが残りました。INFO や WARN の行は、取り除いても食い違いが続くので、原因ではないということです。「壊れた行が一行だけある入力で、`--fail-on error` が `Fail` を返す」という最小の反例が手に入れば、`parsed.rejected` を数えている行には、すぐにたどり着けます。

この縮める手順は、述語、つまり失敗を再現するかどうかを返す関数さえあれば、入力の種類によらずに使えます。一般的な形に書くと次のようになります。

<!-- standalone -->
```rust
/// `fails` が true を返す（失敗を再現する）限り、要素を一つずつ取り除く。
fn shrink<T: Clone>(input: &[T], fails: impl Fn(&[T]) -> bool) -> Vec<T> {
    assert!(fails(input), "最初の入力で失敗を再現できること");
    let mut current = input.to_vec();
    let mut i = 0;
    while i < current.len() {
        let mut candidate = current.clone();
        candidate.remove(i);
        if fails(&candidate) {
            current = candidate; // 取り除いても失敗する：この要素は原因ではない
        } else {
            i += 1; // 取り除くと失敗が消える：この要素は残す
        }
    }
    current
}

fn main() {
    // 「3 と 7 が両方あると失敗する」不具合を、10個の数から縮める
    let input: Vec<u32> = (1..=10).collect();
    let minimal = shrink(&input, |xs| xs.contains(&3) && xs.contains(&7));
    println!("{} 個 -> {:?}", input.len(), minimal);
    assert_eq!(minimal, vec![3, 7]);
}
```

この例では、十個の数から `[3, 7]` の二つが残ります。どちらか一方でも取り除くと失敗が消えるので、両方が必要だということがわかります。原因が二つの要素の組み合わせにあることも、縮めた結果から読み取れるわけです。

Rubyでも、同じ手順で縮められます。述語はブロックで渡します。

<!-- compare -->
```ruby
# Ruby でも同じ手順で縮められる。述語はブロックで渡す
def shrink(input)
  raise "最初の入力で失敗を再現できること" unless yield(input)
  current = input.dup
  i = 0
  while i < current.size
    candidate = current.dup
    candidate.delete_at(i)
    if yield(candidate)
      current = candidate
    else
      i += 1
    end
  end
  current
end

lines = ["INFO|起動", "WARN|再試行", "壊れた行", "INFO|接続"]
minimal = shrink(lines) { |ls| ls.any? { |l| !l.include?("|") } }
p minimal
raise "縮小の結果が違う" unless minimal == ["壊れた行"]
```

この手順は、デルタデバッグと呼ばれる方法の、最も単純な形です。Python の Hypothesis や Rust の proptest のようなプロパティベーステストの道具は、失敗する入力を見つけると、この縮小を自動で行ってくれます。今回は道具を使わずに手順そのものを書きましたが、考え方は同じです。

縮めた反例は、AIに原因を尋ねるときにも役立ちます。「`app.log` で `--fail-on warn` の件数が違う」と言って六行の入力を渡すより、「壊れた行が一行だけの入力で `Fail` になる」と言って一行の入力を渡すほうが、AIの推測も的を絞ったものになります。第11回で、AIに渡す文脈は役割で選ぶと述べましたが、反例の縮小は、渡す文脈を小さくする方法としても有効です。

ここにも、よくある誤解があります。それは、反例を小さくするのは時間の無駄で、すぐにデバッガを使うほうが早いと思い込むことです。デバッガは、どこで止めればよいかがわかっているときに強い道具です。そして、どこで止めるかを決めるのに役立つのが、小さな反例なのです。入力が一行しかなければ、関数の中を一歩ずつ進めても、数ステップで終わります。

## 10. dbg! で途中の値を観察する

小さな反例が手に入ったら、今度は関数の途中で値がどうなっているのかを観察します。Rust には、そのための `dbg!` マクロがあります。

<!-- standalone -->
```rust
fn count_at_least(levels: &[u8], minimum: u8) -> usize {
    // dbg! は式の値をそのまま返すので、式の途中に差し込める
    dbg!(levels.iter().filter(|&&l| dbg!(l) == minimum).count())
}

fn main() {
    // 0=INFO, 1=WARN, 2=ERROR。WARN 以上は 2 件のはずが、1 件になる
    let n = count_at_least(&[0, 1, 2], 1);
    println!("WARN 以上: {n}");
    assert_eq!(n, 1, "== で比べると ERROR が漏れることを観察する");
}
```

これを実行すると、標準エラーに次のような行が出ます。

```text
[src/main.rs:3:37] l = 0
[src/main.rs:3:37] l = 1
[src/main.rs:3:37] l = 2
[src/main.rs:3:5] levels.iter().filter(|&&l| dbg!(l) == minimum).count() = 1
```

`filter` に渡された値が0、1、2と順に表示され、最後に `count()` の結果が1であることがわかります。WARN（1）だけが数えられ、ERROR（2）が漏れていることが、これで観察できました。

`dbg!` は、ファイル名、行、式の文字列、そしてその値を標準エラーに書き出し、値をそのまま返します。`println!` と違って、式の途中に差し込んでも、型や処理の流れを変えません。また、書き出し先が標準エラーなので、標準出力の内容を確かめるテストにも影響しません。値は `Debug` で表示されるので、構造体を表示したいときには `#[derive(Debug)]` が必要です。

注意しておきたいのは、`dbg!` が値の所有権を取ってから返す、という点です。`dbg!(x)` と書くと `x` が移動してしまうので、移動させたくない場合は `dbg!(&x)` と参照を渡します。この点は、第15節の診断例でも確かめます。

観察が終わったら、`dbg!` は消しておきます。Clippy の `dbg_macro` という Lint を有効にしておくと、消し忘れを見つけられます。ただし、この Lint も既定では無効の分類（restriction）に置かれているので、使うときは `Cargo.toml` の `[lints.clippy]` に `dbg_macro = "warn"` と書いて有効にします。

テストの中で `dbg!` を使った場合、成功したテストの標準エラーは表示されず、失敗したテストの出力にだけ現れます。成功したテストの出力も見たいときは、`cargo test -- --nocapture` を使います。

他の言語では、Python の `print(f"{x=}")`、Ruby の `p x`、Java の `System.err.println` などが近い道具です。Rust の `dbg!` がこれらと違うのは、値を返すので式の中に書けることと、ファイル名と行を自動で付けてくれることです。

## 11. 原因を直し、回帰テストを別のファイルに置く

観察によって原因がわかったら、それを直します。starter の `gate.rs` に含まれる不具合は、二つありました。それぞれの原因の行と直し方、見つけたテストを表にまとめます。

![原因を直し、回帰テストを別のファイルに置くの表（列：不具合・原因の行・直し方・見つけたテスト）](figures/tables/table-07.png)

一つ目の不具合は授業内の契約で見つかり、二つ目は `--include-ignored` を付けたときに見つかります。直すときは、一つずつ直して、そのたびに契約を実行します。二つを同時に直してしまうと、どちらの修正がどのテストを通したのかがわからなくなるからです。

直したら、第9節で手に入れた最小の反例を、回帰テストとして残しておきます。置き場所は、凍結した `tests/requirements.rs` ではなく、別のファイルである `tests/regressions.rs` です。

```rust
//! 第12回のデバッグで見つけた不具合の回帰テスト。凍結契約（requirements.rs）とは別のファイルに置く。

use logsum::gate::{Verdict, count_at_least, judge};
use logsum::parse::{Policy, parse_text};
use logsum::{Level, Record};

#[test]
fn error_counts_toward_warn_threshold() {
    // 不具合1：`==` で比べていたため、WARN を指定すると ERROR が数えられなかった。
    let records = [Record::new(Level::Error, "x")];
    assert_eq!(count_at_least(&records, Level::Warn), 1);
}

#[test]
fn rejected_line_is_not_an_error() {
    // 不具合2：読み飛ばした行を ERROR 相当として数えていた。最小の反例は「不正な行が1行だけ」。
    let parsed = parse_text("ERROR\n", Policy::Skip).unwrap();
    assert_eq!(parsed.rejected.len(), 1);
    assert_eq!(judge(&parsed, Some(Level::Error)), Verdict::Pass);
}
```

二つのテストのコメントに、それぞれどの不具合を防ぐためのものかを書いてあります。

回帰テストを契約とは別のファイルに置くのには、二つの理由があります。一つは、凍結した契約は sha256 で固定されているので、書き加えると検証で差が出てしまうことです。もう一つは、役割の違いです。契約はバイナリを外から起動して、利用者から見た振る舞いを確かめるものです。一方、回帰テストはライブラリの関数を直接呼ぶので、内部の設計に依存しています。完成例の内部の関数名を変えれば回帰テストは書き直しになりますが、契約のほうは変わりません。依存するものの違うテストを同じファイルに混ぜてしまうと、どちらを変えてよいのかがわかりにくくなります。

回帰テストの入力には、反例を縮めた結果をそのまま使っています。`app.log` の六行ではなく、記録一件や不正な行一行です。入力が小さいので、将来このテストが落ちたときに、原因の場所がすぐにわかります。

なお、Rust の統合テスト、つまり `tests/` の下に置いたファイルは、ファイルごとに別のクレートとしてビルドされます。そのため、`tests/regressions.rs` から呼べるのは、ライブラリの `pub` な項目だけです。`count_at_least` と `judge` が `pub` になっていて、`logsum::gate` から見えるのは、第8回でライブラリの公開範囲を決めておいたからです。

ここで、よくある誤解に触れておきます。それは、不具合を直したら、それを見つけるためのテストも消してよいと思い込むことです。回帰テストは、直した不具合が戻ってこないことを確かめるためにあります。`==` と `>=` の取り違えのような誤解は、別の人やAIが同じ場所を書き直したときに、また起こりうるのです。

## 12. 実行した範囲だけを報告する

不具合を直し、回帰テストを置いたら、検証の結果を報告します。ところが、報告の書き方ひとつで、同じ実行結果が、実際より強い主張に見えてしまうことがあります。第1節で、説明と証拠を分けると述べたことを、今度は自分の報告に当てはめるわけです。

![検証したという言葉を、再現できる証拠へ。対象の版：何のソースを確認したか。コマンドと結果：実行環境と終了状態を残す。適用できる範囲：実行していない経路を成功と書かない](figures/evidence-chain.png)

図6：検証したという言葉を、再現できる証拠へ。

図6のように、「検証した」という言葉を、対象の版、コマンドと結果、適用できる範囲という、再現できる証拠に置き換えていきます。よく見かける報告の書き方と、それが実際に確かめた範囲とを並べたのが次の表です。

![実行した範囲だけを報告するの表（列：報告の書き方・実際に確かめた範囲）](figures/tables/table-08.png)

表の最後の行には、とくに注意が必要です。この講座のリポジトリの GitHub Actions は、`develop` と `main` へのプルリクエストでだけ動くように設定されています。作業ブランチに push しただけでは CI は動かず、緑の表示も出ません。CI の設定を読まずに「CI が通った」と書くと、実行されていない検証を成功として報告することになってしまいます。

では、報告には何を書けばよいのでしょうか。次の項目を入れます。

- 対象の版：ブランチ名とコミットの短い ID。
- 環境：OS と rustc のバージョン（`rustc --version` の出力）。
- 実行したコマンド：`--include-ignored` などの指定も省かずに書く。
- 結果：成功・失敗・ignored の件数。失敗があればそのテスト名。
- 確かめていないこと：実行していない経路、試していない環境、読んでいないファイル。

この最後の「確かめていないこと」は、第11回の依頼文で、AIに返してもらうように頼んだものと同じ項目です。AIに求めることは、自分の報告にも求めるのが筋でしょう。これらの項目をそろえた報告の例を示します。

```text
対象：docs/fail-on（a1b2c3d）
環境：Linux x86_64、rustc 1.100.1
実行：cargo test --locked -- --include-ignored
結果：requirements 10件成功、regressions 2件成功、単体テスト 5件成功、0件失敗、0件 ignored
確かめていないこと：Windows での終了コード、--timeout-ms と --mode rayon の組み合わせ
```

ここにも、よくある誤解があります。それは、確かめていないことを書くと、報告の価値が下がると思い込むことです。読み手は、この報告を根拠にして、統合やリリースを判断します。確かめていない範囲が書いてあれば、読み手はそこを自分で確かめるか、リスクとして受け入れるかを選べます。書いていなければ、確かめたものとして扱われてしまいます。

## 13. 配布コードを読む

ここで、今回の配布物の全体を確かめておきます。どこに何が置いてあるかは、次の表のとおりです。

![配布コードを読むの表（列：場所・中身）](figures/tables/table-09.png)

表で参照しているもの：[exercises/starter/src/gate.rs](../exercises/starter/src/gate.rs)、[exercises/starter/tests/requirements.rs](../exercises/starter/tests/requirements.rs)、[examples/proposals](../examples/proposals)、[examples/demo/src/bin/minimize.rs](../examples/demo/src/bin/minimize.rs)、[solutions/reference/tests/regressions.rs](../solutions/reference/tests/regressions.rs)

starter の `gate.rs` のうち、第7節で見た部分以外、つまり `Verdict`、`exit_code`、そして `judge` の「指定がなければ `Pass`」の部分は、第11回の完成例と同じです。`main.rs`・`app.rs`・`cli.rs` も第11回の完成例と同じなので、直すべき場所は `gate.rs` だけです。

その `app.rs` の `run` を、改めて見ておきます。読み込み、出力、判定の順に処理しています。

```rust
pub fn run(args: &Args, out: &mut dyn Write) -> anyhow::Result<Verdict> {
    let parsed = merge(load_all(args)?);
    report(args, &parsed, out)?;
    Ok(judge(&parsed, args.fail_on.map(Level::from)))
}
```

`load_all` の `?` で読み込みの失敗が `Err` になると、`report` と `judge` には進みません。そして `main` では、`?` がその `Err` を `anyhow` に渡し、終了コード1で終わります。これが、「読み込みの失敗（1）が判定（3）に優先する」という ADR-0001 の決定を実現している部分です。第4節で見た exit-early の差分は、この順序のうち、`report` と `judge` を入れ替えてしまっていたわけです。

`main.rs` のほうでは、判定を終了コードに変えています。

```rust
let verdict = app::run(&args, &mut out)?;
out.flush()?;
if let Verdict::Fail { level, count } = verdict {
    eprintln!("logsum: {} 以上の記録が {count} 件あります", level.label());
}
Ok(ExitCode::from(verdict.exit_code()))
```

ここで `flush` を判定より先に呼んでいるのは、出力の失敗、たとえばパイプの相手が先に終わってしまった場合などを、終了コード1として報告するためです。もし `flush` に失敗したのに終了コード3を返してしまうと、CI の利用者は「ERROR があった」と読んでしまい、出力が欠けたことに気付きません。

## 14. テストは何を確かめているか

配布物を確かめたので、最後にテストの全体像も見ておきます。今回、starter と完成例で実行するテストは、三種類あります。

![テストは何を確かめているかの表（列：ファイル・種類・件数・確かめること）](figures/tables/table-10.png)

starter を配布した直後の状態では、`cargo test --test requirements` を実行すると、5件成功・1件失敗・4件保留になります。`--include-ignored` を付けると、8件成功・2件失敗になります。一方で、単体テストはすべて成功します。第7節で見たとおり、これこそが「同じ誤解から作られたテスト」の印です。

完成例のほうでは、`cargo test --locked -- --include-ignored` を実行すると、すべてのテストが成功します。

## 15. 演習と事後課題

ここまでの内容を踏まえて、演習に移ります。授業内の演習は、この回の最後の[演習問題](#演習問題)にまとめてあり、次の五つの段階で進めます。

1. 三つの提案を第11回の starter の別々の複製に当て、凍結した契約を `--include-ignored` 付きで実行する。その結果を第3節の表と照らし合わせ、提案ごとに採否とその理由を一文で書く。
2. 今回の starter で `cargo test --test requirements` を実行し、失敗の出力から推測を一つ立てる。
3. その推測を確かめるための最小の入力を作る。`minimize` の例を参考にしても、自分で縮めてもよい。
4. `gate.rs` の不具合を一つずつ直し、直すたびに契約を実行する。単体テストの誤った期待値も、要求に合わせて直す。
5. 最小の反例を `tests/regressions.rs` に回帰テストとして置く。

二つ目の段階では、まず次のように一件だけを実行してみるとよいでしょう。

```sh
cd lectures/12-ai-verification-and-debugging/exercises/starter
cargo test --locked --test requirements higher_levels_also_count
```

演習とあわせて、診断例も三つ用意してあります。

一つ目の [rejected.rs](../examples/diagnostics/rejected.rs) は、`Result<Vec<u32>, ()>` を返す関数の戻り値に、そのまま `.len()` を呼んでいるために E0599（メソッドが見つからない）になる例です。`Result` には `len` というメソッドはありません。`Vec` の `len` を呼ぶには、先に `?` か `match` を使って、`Ok` の中身を取り出す必要があります。「失敗しうる」という情報を、型が呼び出し側に強制している例で、AIが生成したコードであっても、この種の取り違えはコンパイラが見つけてくれます。

二つ目の [moved_by_dbg.rs](../examples/diagnostics/moved_by_dbg.rs) は、第10節で扱った `dbg!` で観察しようとして、かえってコードを壊してしまう例です。

```rust,compile_fail,E0382
fn main() {
    let records = vec!["INFO|a".to_string(), "ERROR|b".to_string()];
    dbg!(records);
    println!("{}", records.len());
}
```

これをコンパイルすると、次のエラーが出ます。

```text
error[E0382]: borrow of moved value: `records`
 --> examples/diagnostics/moved_by_dbg.rs:8:20
  |
6 |     let records = vec!["INFO|a".to_string(), "ERROR|b".to_string()];
  |         ------- move occurs because `records` has type `Vec<String>`, which does not implement the `Copy` trait
7 |     dbg!(records);
  |     ------------- value moved here
8 |     println!("{}", records.len());
  |                    ^^^^^^^ value borrowed here after move
  |
help: consider borrowing instead of transferring ownership
  |
7 |     dbg!(&records);
  |          +
```

第10節で述べたとおり、`dbg!` は受け取った値をそのまま返すマクロなので、値を渡すと所有権が `dbg!` に移ってしまいます。観察するときは、`dbg!(&records)` と参照を渡します。エラーの `help:` も、同じ直し方を示しています。

三つ目の [missing_partial_ord.rs](../examples/diagnostics/missing_partial_ord.rs) は、今回の不具合、つまり `==` で比べていたところを `>=` に直した時点で、コンパイルが止まってしまう例です。

```rust,compile_fail,E0369
#[derive(Clone, Copy, PartialEq)]
enum Level {
    Info,
    Warn,
    Error,
}

fn count_at_least(levels: &[Level], minimum: Level) -> usize {
    levels.iter().filter(|level| **level >= minimum).count()
}

fn main() {
    let levels = [Level::Info, Level::Warn, Level::Error];
    println!("{}", count_at_least(&levels, Level::Warn));
}
```

これをコンパイルすると、次のエラーが出ます。

```text
error[E0369]: binary operation `>=` cannot be applied to type `Level`
  --> examples/diagnostics/missing_partial_ord.rs:13:42
   |
13 |     levels.iter().filter(|level| **level >= minimum).count()
   |                                  ------- ^^ ------- Level
   |                                  |
   |                                  Level
   |
note: an implementation of `PartialOrd` might be missing for `Level`
```

この例の `Level` が derive しているのは `PartialEq` だけなので、大小を比べる手段がありません。`#[derive(PartialEq, PartialOrd)]` とすれば、variant の宣言順（`Info < Warn < Error`）で比べられるようになります。順序が宣言順で決まるので、variant の並びを入れ替えると、判定の結果も変わってしまいます。第11回の ADR に「依存している既存の決定」として書いておいたのは、このことでした。

一方で、コンパイラが見つけてくれない種類の誤りもあります。`==` と `>=` の取り違えや、数えるべきでないものを数えてしまう誤りがそうです。こうした誤りを見つけるのが、今回扱ったテストと反例の役割です。

授業の後に取り組む事後課題は、`--include-ignored` で全件を通すことと、三つの提案についての検証報告を、第12節の形式で書くことです。詳しくは [事後課題](../assignments/homework.md) にあります。

## 16. まとめと次回

最後に、今回の内容を振り返っておきます。要点は次の四つです。

- AIの説明は根拠になりません。版・環境・コマンド・結果をそろえた観察が根拠になります。採用の判断は、凍結した契約を `--include-ignored` まで含めて実行した結果で行います。
- テストの期待値が実装の出力から作られていると、同じ誤りを見逃します。期待値は要求から来ている必要があります。
- テストが落ちたら、失敗の出力を読み、推測を一つ立て、反例を小さくして確かめます。最小の反例は、凍結した契約とは別のファイルに回帰テストとして残します。
- テストと Lint がすべて通っても、差分を一行ずつ読んで理由を説明できるかを確かめる作業は残ります。

一方で、今回は扱わなかったものもあります。デバッガ（`rust-gdb`・`rust-lldb`・IDE のデバッガ）の操作、プロパティベーステストの道具（proptest など）、性能の測定（`cargo bench` やプロファイラ）は、この講座の範囲外です。

次回は、検証の結果をレビューの判定にまとめ、統合とリリースへと進みます。三つの提案に今回付けた判定、すなわち不採用・不採用・修正を求めて再提出を、T-RDE の六つの観点で書き直します。また、JSON 出力に判定の結果を加えてほしいという要求に応えて、凍結した契約を ADR に基づいて改訂し、最終成果物として発表します。

## 一次資料

- [std::process::exit](https://doc.rust-lang.org/std/process/fn.exit.html)：デストラクタが実行されないことと、`main` の戻り値で終了コードを表す推奨。
- [std::dbg!](https://doc.rust-lang.org/std/macro.dbg.html)：出力の形式、所有権の扱い、標準エラーへの書き込み。
- [The Rust Programming Language 11.2 Controlling How Tests Are Run](https://doc.rust-lang.org/book/ch11-02-running-tests.html)：テスト名での絞り込み、`--ignored`、`--nocapture`、`--test-threads`。
- [The rustc book: Tests（テストランナーの指定）](https://doc.rust-lang.org/rustc/tests/index.html)：`--include-ignored` と `--exact` を含むテストバイナリの指定。
- [std::backtrace と RUST_BACKTRACE](https://doc.rust-lang.org/std/backtrace/index.html)：バックトレースの取得を制御する環境変数。
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/master/index.html)：`redundant_clone`（nursery）と `dbg_macro`（restriction）の分類。
- [Rust Compiler Error Index: E0599](https://doc.rust-lang.org/error_codes/E0599.html)：メソッドが見つからない場合の説明。
- [GNU diffutils: Unified Format](https://www.gnu.org/software/diffutils/manual/html_node/Unified-Format.html)：差分の形式の定義。

## 添付標準との対応

この本文で使った MDES の Evolve 相（Test First・Red・Green・Refactor・Review）と、説明・推測・観察・証拠の区別は、社内標準 [MDES マニフェストの参照コピー](../../../docs/standards/zyx-mdes-manifest.md) の14章（Test First）、15章（CI）、16章（T-RDE）、18章（Review）に対応します。演習に必要な定義は本文の第1・3・7・11・12節に書いたので、標準を読まなくても進められます。この回の四相の扱いは [mdes.md](../mdes.md) にまとめてあります。教材が標準の手順をどこまで実際に運用したか（ブランチ、PR、CI）は、[全体監査](../../../docs/mdes-alignment-audit.md) で資料の有無と区別して記録しています。

## 演習問題

第11回で凍結した `--fail-on` の契約を変えずに、AIから受け取った三つの提案（差分）と、不具合を含む `gate.rs` を検証する。契約を `--include-ignored` まで含めて実行し、失敗を読み、反例を小さくして原因を直し、回帰テストを別のファイルに置く。

### 実装の契約

starter は第11回の完成例に、AIが書いた `gate.rs` を入れたもの。`main.rs`・`app.rs`・`cli.rs` と凍結した契約 `tests/requirements.rs`（第11回と同じ sha256）は変えない。直す場所は `src/gate.rs` だけで、回帰テストは `tests/regressions.rs` に新しく書く。

#### count_at_least

`==` で比べているため、`--fail-on warn` で ERROR を数えない。`>=` に直す。付いてきた単体テスト `counts_the_given_level` は同じ誤解で期待値を書いているので、要求（WARN 以上で2件）に合わせて直す。

#### judge

`parsed.rejected.len()` を件数に足しているため、`--skip` で読み飛ばした行が判定に入る。ADR-0001 のとおり、受け付けた記録だけを数える。この不具合は `--include-ignored` を付けたときに `skipped_lines_never_count` で見つかる。

### 進め方

1. 三つの提案を、第11回の starter の別々の複製に当てる（`patch -p1`）。複製ごとに `target` を消し、凍結した契約を `cargo test --locked --test requirements -- --include-ignored` で実行する。
2. 提案ごとに、失敗したテストと採否の理由を一文で書く。全件通る提案も、差分を一行ずつ読んで判断する。
3. この回の starter で `cargo test --locked --test requirements` を実行する。初期状態は check 成功、test は5件成功・1件失敗・4件保留。
4. 失敗の出力（テスト名・行・値）から推測を一つ立て、確かめる最小の入力を作る。
5. `gate.rs` の不具合を一つずつ直し、そのたびに契約を実行する。単体テストの誤った期待値も直す。
6. 最小の反例を `tests/regressions.rs` に回帰テストとして置く。
7. examples/diagnostics/ の三つの診断例の可否を先に予測し、実行して照合する。

凍結した契約の削除・無効化・書き換えでは完了としない。

### 提出

提案ごとの採否と理由、`gate.rs` の修正、回帰テスト、診断の予測と修正、実行結果の報告（版・環境・コマンド・件数・確かめていないこと）。事後課題は[詳細](../assignments/homework.md)を参照する。
