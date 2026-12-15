# 第12回 講義テキスト：AI生成コードの検証とデバッグ

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改訂: 2026-12-14 / 120分 / Rust edition 2024 / rustc 1.100.1

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

第11回では、`logsum --fail-on LEVEL` の要求を Manifest と ADR にまとめ、受け入れテストを書いて sha256 で凍結しました。今回は、その契約を変えずに、AIから受け取ったものを検証します。受け取るものは二種類です。

- 第11回の starter に当てる三つの提案（差分のファイル）。どれも「`--fail-on` を実装しました」という説明が付いています。
- AIが書いた `gate.rs` を含む starter。単体テストは通りますが、凍結した契約の一件が落ちます。

今回の問いは「生成物の説明に頼らず、何を根拠に正しさを判断するか」です。説明が流暢でも、コンパイルが通っても、AIが付けたテストが通っても、それだけでは要求を満たした証拠になりません。証拠になるのは、要求から独立して書いた契約を、どの版のコードに対して、どのコマンドで実行し、何が起きたかの記録です。

| 時間 | 内容 |
| --- | --- |
| 0〜15分 | 説明・推測・観察・証拠を分ける。受け取った三つの提案と一つの実装 |
| 15〜35分 | 提案を当てて契約を全件実行する。exit-early と count-rejected の失敗を読む |
| 35〜55分 | extra-clone：テストも Lint も通る提案を差分で読む。同じ誤解から作られたテスト |
| 55〜100分 | 演習：失敗を読み、反例を小さくし、原因を直し、回帰テストを置く |
| 100〜120分 | 実行した範囲の報告と、第13回のレビューへの引き継ぎ |

この回を終えると、次のことができるようになります。

- AIの説明・自分の推測・実行して観察したこと・再現できる証拠を分けて書ける。
- 差分を starter に当て、凍結した契約を `--include-ignored` まで含めて実行し、提案ごとに採否を判断できる。
- テストが落ちたときに、失敗の出力・テスト名の絞り込み・`RUST_BACKTRACE`・`dbg!` を使って原因に近づける。
- 失敗する入力を、失敗したまま小さくし、最小の反例を回帰テストとして凍結した契約とは別のファイルに置ける。
- テストも Clippy も通る提案から、差分を読んで残る問題を見つけられる。
- CI と手元の実行結果を、実行した範囲より強く言わずに報告できる。

## 1. 説明・推測・観察・証拠を分ける

AIの提案には、たいてい説明が付いています。「`--fail-on` を実装しました。テストも通ります。読み飛ばした行も安全側に倒して数えるようにしました」。この一文には、性質の違う主張が混ざっています。

| 種類 | 例 | 根拠になるか |
| --- | --- | --- |
| 説明 | 「テストも通ります」（AIの文） | ならない。何をどの版で実行したかが書かれていない |
| 推測 | 「`==` なら WARN を指定すると ERROR が漏れそう」（読み手の考え） | 調べる方向を決める手がかり。まだ根拠ではない |
| 観察 | `higher_levels_also_count` が終了コード3を返し、標準エラーに `2` が出た | 根拠の材料。再現の条件を付けると証拠になる |
| 証拠 | 版（コミット）・コマンド・環境・結果をそろえた記録 | なる。他の人が同じ手順で同じ結果を得られる |

説明を受け取ったら、まず「この文は、どの観察から言えるか」を考えます。「テストも通ります」は、どのテストを、どの版に対して、`--include-ignored` を付けて実行したのかが分からなければ、観察ではありません。AIが本当にテストを実行した場合でも、その環境と手元の環境が同じとは限らないので、自分で実行して観察に変えます。

よくある誤解は、AIの説明が具体的で筋が通っていれば、内容も正しいと思い込むことです。説明の流暢さは、言語モデルが得意とする性質そのものです。「安全側に倒して数える」という説明は筋が通って聞こえますが、第11回の ADR-0001 は、読み飛ばした行を数えないと決めています。説明が筋の通っていることと、要求に合っていることは別の問題です。

![実装と期待値を、同じ誤りから作らない。要求と不変条件：利用者の問題から基準を作る。実装候補と受け入れテスト：独立して作り、照合する。採否の判断：反例、差分、未確認条件を記録](figures/independent-verification.png)

推測は役に立ちます。ただし、推測は調べる方向を決めるためのもので、結論に使うものではありません。「たぶん `==` のせいだ」と思ったら、それを確かめる最小の入力を作り、実行して観察に変えます。第9節の「反例を小さくする」は、推測を観察に変える手順の一つです。

## 2. 受け取ったもの：三つの提案と一つの実装

今回の題材は [examples/proposals](../examples/proposals) にある三つの差分と、[exercises/starter](../exercises/starter) の `gate.rs` です。差分は、第11回の starter（`gate.rs` が `todo!` のまま）に当てる形で作ってあります。

| 名前 | 変更するファイル | AIの説明（要約） |
| --- | --- | --- |
| [exit-early](../examples/proposals/exit-early.diff) | `gate.rs`・`app.rs` | 基準を超えたら、その場で終了コード3で終わる。余計な出力をせず CI を早く止められる |
| [count-rejected](../examples/proposals/count-rejected.diff) | `gate.rs` | 読み飛ばした行は内容が壊れているので、安全側に倒して基準を超えたものとして数える |
| [extra-clone](../examples/proposals/extra-clone.diff) | `gate.rs` | 元の記録を変えないよう、複製してから数える |

三つとも、`count_at_least` の中身は `>=` で正しく書かれています。違いは、その周りの判断にあります。どれもコンパイルは通り、第11回の授業内の六件のうち何件かは成功します。

差分は unified diff の形式で書かれています。`---` と `+++` の行が対象のファイル、`@@` の行が変更の位置、`-` で始まる行が消える行、`+` で始まる行が加わる行です。Git の `git diff` が出力する形式と同じなので、Python・Ruby・Java のプロジェクトでレビューをしてきた人には見慣れた形のはずです。

差分を当てるには、starter の複製を作り、その中で `patch` を使います。

```sh
cp -r ../11-ai-specification-and-delegation/exercises/starter /tmp/exit-early
cd /tmp/exit-early
rm -rf target
patch -p1 --dry-run -i "$OLDPWD/examples/proposals/exit-early.diff"   # 当たるかだけ試す
patch -p1 -i "$OLDPWD/examples/proposals/exit-early.diff"
```

`-p1` は、差分のパスの先頭にある `a/` と `b/` を一段取り除く指定です。Git の管理下なら `git apply --check` と `git apply` でも同じことができます。`--dry-run` で当たることを確かめてから当てると、途中まで当たった中途半端な状態を避けられます。

提案ごとに別の複製を作るのは、提案どうしが混ざらないようにするためです。`target` を消しておくのも同じ理由です。Cargo の `target` ディレクトリを複数の複製で共有すると、ある複製のビルド結果が別の複製のテストに使われることがあり、観察が別の提案の結果になってしまいます。この教材の検証スクリプトでも、実際にこの混同が起きたので、提案ごとに別の `CARGO_TARGET_DIR` を使うように直しています。

よくある誤解は、差分が小さければレビューも簡単だと思い込むことです。exit-early の差分は十行足らずですが、変えているのは「出力してから判定する」という、ADR-0001 の中心の決定です。差分の大きさと、変えている判断の大きさは比例しません。

## 3. 採用の前に、契約を全件実行する

差分を当てたら、第11回で決めた採用の手順のとおり、凍結した契約を `--include-ignored` 付きで全件実行します。

```sh
cargo test --locked --test requirements -- --include-ignored
```

三つの提案の結果は次のとおりです（rustc 1.100.1、Linux x86_64 で実行）。

| 提案 | 結果 | 失敗したテスト |
| --- | --- | --- |
| exit-early | 7件成功・3件失敗 | `fail_on_error_exits_3_after_full_report`、`any_file_can_trigger`、`json_output_is_unchanged` |
| count-rejected | 9件成功・1件失敗 | `skipped_lines_never_count` |
| extra-clone | 10件成功 | なし |

`--include-ignored` を付けなかった場合を考えてみます。count-rejected で落ちる `skipped_lines_never_count` は、第11回で事後課題に回した `#[ignore]` のテストです。付けずに実行すると、count-rejected は授業内の六件をすべて通します。「テストは通りました」という報告は、この時点では嘘ではありません。ただ、契約の十件のうち六件しか実行していないので、「契約を満たした」とは言えません。

Cargo のテストランナーには、`#[ignore]` のテストの扱いを変える二つの指定があります。

| 指定 | 実行するテスト |
| --- | --- |
| なし | `#[ignore]` の付いていないテストだけ |
| `-- --ignored` | `#[ignore]` の付いたテストだけ |
| `-- --include-ignored` | すべてのテスト |

`--ignored` だけを実行して成功しても、残りのテストは実行されていません。採用の判断に使うのは `--include-ignored` です。

この時点で、exit-early と count-rejected は不採用と決められます。凍結した契約が落ちる提案は、どれほど説明に説得力があっても採用しません。理由は単純で、契約は要求から独立して書いたものだからです。提案が契約に合わないなら、変えるべきは提案の側です。

一方で、契約が間違っている可能性も考えます。テストが要求を誤って表しているなら、直すべきはテストです。ただしその判断は、提案を採用したいという動機からではなく、要求に戻って行います。第13回では、実際に ADR に基づいて契約を一度改訂します。改訂には、理由と以前の sha256 を残します。

## 4. exit-early：出力の前に終了する提案

exit-early の差分の中心は `app.rs` の数行です。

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

`fail_on_error_exits_3_after_full_report` の失敗の出力は次のとおりです。

```text
---- fail_on_error_exits_3_after_full_report stdout ----

thread 'fail_on_error_exits_3_after_full_report' panicked at tests/requirements.rs:41:5:
assertion `left == right` failed
  left: ""
 right: "files=1 INFO=1 WARN=2 ERROR=3 rejected=0\n   2 再試行します\n   2 接続できません\n   1 容量が不足しています\n"
```

`left` が空文字列なので、標準出力に何も出ていません。終了コード3と標準エラーの行は正しく出ているので、CI のジョブは期待どおり失敗します。足りないのは、なぜ失敗したかを確かめるためのレポートです。第11回の Manifest で「レポートを保ったまま」と書いたのは、この状況を避けるためでした。

この提案には、もう一つの問題があります。`std::process::exit` は、その場でプロセスを終わらせ、呼び出し元のスタックにある値のデストラクタ（`Drop`）を実行しません。標準出力を `BufWriter` で包んでいた場合、バッファに残った出力は書き出されずに消えます。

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

この例を実行すると、一回目の呼び出しの二行だけが出力されます。二回目の呼び出しでは、`writeln!` で書いた行はバッファに入ったまま、`Guard` の `drop` も呼ばれずにプロセスが終わります。`std::process::exit` の公式の説明にも、現在のスタックや他のスレッドのデストラクタは実行されないと書かれています。

logsum の完成例は、`main` が `ExitCode` を返す形にしています。`main` から戻るときには、すべてのデストラクタが通常どおり実行され、標準出力のロックも解放されます。終了コードを変えたいだけなら、`process::exit` ではなく `main` の戻り値で表すのが Rust の標準的な形です。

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

Java の `System.exit` は、実行中の `try` の `finally` を飛ばします。Python の `os._exit` は、`finally` もバッファの書き出しも行わずに終わります（`sys.exit` は例外を投げるので `finally` は動きます）。Ruby の `exit!` も `ensure` を実行しません。どの言語でも「プロセスをその場で終わらせる」関数は、後始末を飛ばす代わりに速く確実に終わる、という同じ取引をしています。

よくある誤解は、`process::exit` は `return` の強い版だと思い込むことです。`return` は呼び出し元へ戻り、スコープの終わりで値を片付けます。`process::exit` は呼び出し元へ戻りません。戻らないので、呼び出し元が後で行うはずだった出力も、片付けも起きません。型の上でも、`process::exit` の戻り値の型は `!`（never）で、「この関数は戻ってこない」ことを表しています。

## 5. count-rejected：決定を書き換える提案

count-rejected の差分は `judge` の一行です。

```rust
// 提案：読み飛ばした行は内容が壊れているので、安全側に倒して基準を超えたものとして数える。
match count_at_least(&parsed.records, level) + parsed.rejected.len() {
    0 => Verdict::Pass,
    count => Verdict::Fail { level, count },
}
```

`skipped_lines_never_count` は、`junk.log`（一行目が正しい INFO、二・三行目が本文に ERROR と書かれた不正な行）を `--skip --fail-on error` で集計し、終了コード0を期待します。この提案では終了コード3になります。

```text
assertion `left == right` failed
  left: Some(3)
 right: Some(0)
```

この提案の問題は、コードの誤りというより、判断の書き換えです。第11回の ADR-0001 は、読み飛ばした行を数えないと決めました。理由は二つあります。読み飛ばした行はレベルが確定していないこと、そして壊れた行で止めたい利用者には既定の `--stop`（終了コード1）がすでにあることです。count-rejected は、「壊れた行が多いほど失敗しやすい」という、Manifest に書いていない別の基準を持ち込んでいます。

「安全側に倒す」という言葉には注意が要ります。何が安全かは、誰にとっての安全かで変わります。ERROR を見落とさないことを優先する利用者にとっては安全でも、`--skip` で壊れた行を承知のうえで読み飛ばしている利用者にとっては、理由の分からないジョブの失敗です。どちらを優先するかを決めたのが ADR で、AIの提案がその決定を黙って書き換えることは認めません。

提案の考え方そのものに価値があると思ったら、採用ではなく、Manifest か ADR の見直しとして扱います。たとえば「読み飛ばした行の数で失敗させるオプションが欲しい」という要求が利用者から出たなら、それは新しい Manifest の候補です。既存の決定とは別の受け入れ条件と別のテストを持つ、別の変更になります。

よくある誤解は、テストを一件だけ落とす提案は「ほぼ正しい」と思い込むことです。落ちた一件が、設計の中心の決定を表しているなら、その提案は決定を一つ覆しています。失敗したテストの件数ではなく、失敗したテストが何を守っていたかで判断します。

## 6. extra-clone：テストも Lint も通る提案

extra-clone は、凍結した契約の十件をすべて通します。Clippy も既定の設定（`-D warnings`）で何も指摘しません。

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

`records.to_vec()` は、スライスの要素をすべて複製した新しい `Vec` を作ります。`Record` は `String` のメッセージを持つので、記録の件数だけ文字列の領域も確保されます。数えるだけなら、複製は要りません。

AIの説明は「元の記録を変えないよう」でした。しかし、引数は `&[Record]`（共有参照のスライス）です。Rust の借用規則により、共有参照を通して要素を書き換えることはできません。元の記録が変わらないことは、すでに型が保証しています。複製はその保証を二重にしているだけで、何も守っていません。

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

二つの関数は同じ値を返します。テストは値を確かめるので、どちらも合格します。違いは、二つ目の関数が呼ばれるたびに千件分の `Record` と `String` を確保して捨てることです。`logsum` の判定は一回しか呼ばれないので、実際の影響は小さいでしょう。それでも、この差分を採用すると、「借用で足りるところで複製する」書き方がコードベースに一つ増え、次に読む人やAIがそれを手本にします。

Clippy にも `redundant_clone` という Lint がありますが、既定では有効になっていない分類（nursery）に置かれています。仮に有効にしても、`to_vec` で作った複製をその場で読むだけのこの形は対象外です。Lint は「よくある誤り」の型を見つける道具で、「この複製は要るか」という設計の判断はしません。

この提案の扱いは、不採用ではなく「修正を求めて再提出」が妥当です。`to_vec` の行を消すだけで、テストを通したまま問題がなくなります。第13回で扱うレビューの判定でいえば、Request Changes にあたります。

よくある誤解は、テストと Lint がすべて通れば、レビューで見るものは残っていないと思い込むことです。テストは決めた振る舞いを、Lint は決まった型の誤りを確かめます。「なぜこの行があるのか」を説明できない行は、どちらにも引っかかりません。差分を一行ずつ読み、各行の理由を説明できるかを確かめる作業は、自動化の後にも残ります。

![候補の問題を、同じ採点へ潰さない。exit-early：出力の前に終了し、契約を破る。count-rejected：ADR-0001の決定を、別の基準へ書き換える。extra-clone：テストもClippyも通る。差分を読んで見つける](figures/review-three-proposals.png)

## 7. 同じ誤解から、実装とテストを作らない

三つの提案とは別に、今回の starter には、AIが書いた `gate.rs` がすでに入っています。この `gate.rs` には単体テストが付いていて、`cargo test --lib` はすべて成功します。

```rust
pub fn count_at_least(records: &[Record], minimum: Level) -> usize {
    // AIの提案：指定したレベルの記録を数える。
    records
        .iter()
        .filter(|record| record.level == minimum)
        .count()
}
```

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

実装は `==`（指定したレベルだけ）で比べ、テストも「WARN を指定したら WARN の一件」を期待しています。実装とテストが同じ解釈から作られているので、両者は一致し、テストは成功します。しかし要求は「WARN 以上」で、正しい件数は WARN と ERROR の二件です。

凍結した契約の `higher_levels_also_count` は、この誤りを見つけます。

```rust
fn higher_levels_also_count() {
    // --fail-on warn は「WARN 以上」。app.log の ERROR 3件と WARN 2件で5件。
    let output = logsum(&["app.log", "--fail-on", "warn"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(stderr(&output).contains('5'), "{}", stderr(&output));
}
```

興味深いのは、終了コードの確認は通ることです。`==` でも WARN が二件あるので、判定は `Fail` になり、終了コードは3です。落ちるのは件数の確認で、標準エラーに `5` ではなく `2` が出ます。もし契約が終了コードだけを確かめていたら、この誤りは見つかりませんでした。契約を書くときに「件数も確かめる」と決めたことが、ここで効いています。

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

Python の pytest でも、Ruby の RSpec でも、Java の JUnit でも、この構図は変わりません。テストの期待値を実装の出力から写すと、テストは実装の鏡になり、実装の誤りを映しても気づかせてくれません。AIに実装とテストを同時に頼むと、この鏡が一度に作られます。第11回で、受け入れテストを実装より先に、要求から書いて凍結したのはこのためです。

AIが付けたテストを捨てる必要はありません。単体テストは、完成例の内部の設計を守るのに役立ちます。ただし、その期待値が要求のどこから来たかを一件ずつ確かめ、要求と食い違うものは直します。今回の演習では、`count_at_least` を直すと `counts_the_given_level` が落ちるので、期待値を要求に合わせて `count: 2` に直し、テスト名も意味に合わせて変えます。

よくある誤解は、テストを増やすほど誤りを見つけやすくなると思い込むことです。同じ誤解から作ったテストは、何件増やしても同じ誤りを見逃します。テストの価値は件数ではなく、期待値が実装とは別の情報源（要求）から来ていることにあります。

## 8. テストが落ちたら、失敗の出力を読む

starter で契約を実行すると、一件が落ちます。

```sh
cd exercises/starter
cargo test --locked --test requirements
```

```text
running 10 tests
test any_file_can_trigger ... ignored, 事後課題: --ignoredで実行
...
test higher_levels_also_count ... FAILED
...
test result: FAILED. 5 passed; 1 failed; 4 ignored; 0 measured; 0 filtered out
```

失敗の出力は、上から順に読みます。まず `---- テスト名 stdout ----` の見出しで、どのテストかを確かめます。次に `panicked at ファイル:行:列` で、どの `assert` が失敗したかを確かめます。最後に `left` と `right`、または `assert!` に渡したメッセージで、何が期待と違ったかを確かめます。

`higher_levels_also_count` の失敗は次のとおりです。

```text
---- higher_levels_also_count stdout ----

thread 'higher_levels_also_count' panicked at tests/requirements.rs:64:5:
logsum: WARN 以上の記録が 2 件あります
```

64行目の `assert!` に、標準エラーの内容をメッセージとして渡しているので、実際に出た文が表示されます。`assert!(条件, "{}", 値)` のように、失敗したときに役立つ値をメッセージに入れておくと、失敗の出力だけで原因に近づけます。Python の `assert x, msg` や JUnit の `assertTrue(msg, x)` と同じ考え方です。

一件だけを繰り返し実行するときは、テスト名で絞り込みます。

| コマンド | 実行するテスト |
| --- | --- |
| `cargo test --test requirements higher` | 名前に `higher` を含むテスト |
| `cargo test --test requirements -- --exact higher_levels_also_count` | 名前が完全に一致するテスト |
| `cargo test --lib gate::` | ライブラリの単体テストのうち `gate::` で始まるもの |
| `cargo test -- --nocapture` | 成功したテストの標準出力も表示する |
| `cargo test -- --test-threads=1` | テストを一つずつ順に実行する |

`--` の前は Cargo への指定、後はテストのバイナリへの指定です。`--test requirements` は「`tests/requirements.rs` のテストだけをビルドして実行する」という Cargo の指定で、`--exact` はテストランナーの指定です。

テストが `panic` で落ちたときにどこから呼ばれたかを知りたい場合は、環境変数 `RUST_BACKTRACE=1` を付けて実行します。

```sh
RUST_BACKTRACE=1 cargo test --locked --test requirements higher
```

バックトレースは、panic した地点から呼び出し元へさかのぼる関数の一覧です。ただし、今回の契約のテストは別のプロセス（`logsum` のバイナリ）を起動して結果を見ているので、バックトレースに出るのはテストの側の関数だけです。`logsum` の中で何が起きたかは、バックトレースからは分かりません。外から見たテストが落ちたら、次は中の関数を直接呼ぶ小さなテストへ移ります。これが次の節の「反例を小さくする」です。

よくある誤解は、テストが落ちたらすぐにコードを読み始めるべきだと思い込むことです。失敗の出力には、どのテストの、どの行の、どの値が違ったかがすでに書かれています。そこから推測を一つ立て、それを確かめる最小の入力を作るほうが、コード全体を読むより速く原因に届きます。

## 9. 反例を小さくする

テストが落ちた入力が大きいと、原因の場所を絞りにくくなります。`app.log` は六行で、`higher_levels_also_count` はその全体を使います。原因を探すには、「失敗したまま、どこまで入力を小さくできるか」を試します。

やり方は単純です。入力から一行を取り除き、まだ失敗するかを試します。失敗が続くなら、その行は原因ではないので取り除いたままにします。失敗が消えたら、その行は原因に関わっているので戻します。これを、どの行を取り除いても失敗が消える状態になるまで繰り返します。残った入力が、最小の反例です。

[examples/demo/src/bin/minimize.rs](../examples/demo/src/bin/minimize.rs) は、この手順を `logsum` のライブラリに当てる例です。starter のもう一つの不具合（読み飛ばした行を数える）を述語として再現し、六行の入力を縮めます。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin minimize
```

```text
6 行 -> 1 行: ["この行は壊れている"]
```

六行のうち、壊れた一行だけが残りました。INFO や WARN の行は、取り除いても食い違いが続くので、原因ではありません。「壊れた行が一行だけある入力で、`--fail-on error` が `Fail` を返す」という最小の反例から、`parsed.rejected` を数えている行にすぐたどり着けます。

縮める手順は、述語（失敗を再現するかどうかを返す関数）さえあれば、入力の種類によらず使えます。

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

この例では、十個の数から `[3, 7]` の二つが残ります。どちらか一方を取り除くと失敗が消えるので、両方が必要だと分かります。原因が二つの要素の組み合わせにあることも、縮めた結果から読み取れます。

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

この手順は、デルタデバッグと呼ばれる方法の最も単純な形です。Python の Hypothesis や Rust の proptest のようなプロパティベーステストの道具は、失敗する入力を見つけたあと、自動でこの縮小を行います。今回は道具を使わずに手順そのものを書きましたが、考え方は同じです。

縮めた反例は、AIに原因を尋ねるときにも役立ちます。「`app.log` で `--fail-on warn` の件数が違う」と六行の入力を渡すより、「壊れた行が一行だけの入力で `Fail` になる」と一行の入力を渡すほうが、AIの推測も的を絞ったものになります。AIに渡す文脈を小さくする方法としても、反例の縮小は有効です。

よくある誤解は、反例を小さくするのは時間の無駄で、すぐにデバッガを使うほうが早いと思い込むことです。デバッガは、どこで止めるかが分かっているときに強い道具です。どこで止めるかを決めるのに、小さな反例が役立ちます。入力が一行なら、関数の中を一歩ずつ進めても数ステップで終わります。

## 10. dbg! で途中の値を観察する

小さな反例が手に入ったら、関数の途中の値を観察します。Rust には、そのための `dbg!` マクロがあります。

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

実行すると、標準エラーに次のような行が出ます。

```text
[src/main.rs:3:37] l = 0
[src/main.rs:3:37] l = 1
[src/main.rs:3:37] l = 2
[src/main.rs:3:5] levels.iter().filter(|&&l| dbg!(l) == minimum).count() = 1
```

`dbg!` は、ファイル名・行・式の文字列・値を標準エラーに書き、値をそのまま返します。`println!` と違って、式の途中に差し込んでも型や流れを変えません。標準エラーに書くので、標準出力の内容を確かめるテストにも影響しません。値は `Debug` で表示されるので、構造体には `#[derive(Debug)]` が要ります。

`dbg!` は値の所有権を取って返します。`dbg!(x)` と書くと `x` が移動するので、移動させたくない場合は `dbg!(&x)` と参照を渡します。

観察が終わったら `dbg!` は消します。Clippy の `dbg_macro` という Lint を有効にすると、消し忘れを見つけられます。この Lint も既定では無効の分類（restriction）にあるので、使うなら `Cargo.toml` の `[lints.clippy]` に `dbg_macro = "warn"` と書いて有効にします。

テストの中で `dbg!` を使った場合、成功したテストの標準エラーは表示されません。失敗したテストの出力にだけ現れます。成功したテストの出力も見たいときは、`cargo test -- --nocapture` を使います。

Python の `print(f"{x=}")`、Ruby の `p x`、Java の `System.err.println` が近い道具です。Rust の `dbg!` は、値を返すので式の中に書けることと、ファイル名と行を自動で付けることが違います。

## 11. 原因を直し、回帰テストを別のファイルに置く

原因が分かったら直します。starter の `gate.rs` の不具合は二つです。

| 不具合 | 原因の行 | 直し方 | 見つけたテスト |
| --- | --- | --- | --- |
| WARN を指定すると ERROR を数えない | `record.level == minimum` | `>=` にする | `higher_levels_also_count` |
| 読み飛ばした行を数える | `+ suspicious`（`parsed.rejected.len()`） | 足さない | `skipped_lines_never_count`（事後課題） |

一つ目は授業内の契約で、二つ目は `--include-ignored` を付けたときに見つかります。直すときは、一つずつ直して、そのたびに契約を実行します。二つを同時に直すと、どちらの修正がどのテストを通したのかが分からなくなります。

直したら、最小の反例を回帰テストとして残します。置き場所は、凍結した `tests/requirements.rs` ではなく、別のファイル `tests/regressions.rs` です。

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

別のファイルに置く理由は二つあります。一つは、凍結した契約は sha256 で固定されていて、書き加えると検証で差が出ることです。もう一つは、役割の違いです。契約はバイナリを外から起動して、利用者から見た振る舞いを確かめます。回帰テストはライブラリの関数を直接呼び、内部の設計に依存します。完成例の内部の関数名を変えたら回帰テストは書き直しになりますが、契約は変わりません。依存するものが違うテストを同じファイルに混ぜると、どちらを変えてよいのかが分かりにくくなります。

回帰テストの入力は、反例を縮めた結果そのものです。`app.log` の六行ではなく、記録一件や不正な行一行です。入力が小さいので、将来このテストが落ちたときに、原因の場所がすぐに分かります。

Rust の統合テスト（`tests/` の下のファイル）は、ファイルごとに別のクレートとしてビルドされます。`tests/regressions.rs` から呼べるのは、ライブラリの `pub` な項目だけです。`count_at_least` と `judge` が `pub` で、`logsum::gate` から見えるのは、第8回でライブラリの公開範囲を決めたからです。

よくある誤解は、不具合を直したらテストも消してよいと思い込むことです。回帰テストは、直した不具合が戻ってこないことを確かめるためのものです。同じ誤解（`==` と `>=` の取り違え）は、別の人やAIが同じ場所を書き直したときに、また起こりえます。

## 12. 実行した範囲だけを報告する

検証が終わったら、結果を報告します。報告の書き方一つで、同じ実行結果がより強い主張に見えてしまうことがあります。

![検証したという言葉を、再現できる証拠へ。対象の版：何のソースを確認したか。コマンドと結果：実行環境と終了状態を残す。適用できる範囲：実行していない経路を成功と書かない](figures/evidence-chain.png)

| 報告の書き方 | 実際に確かめた範囲 |
| --- | --- |
| 「テストは通りました」 | 何のテストか分からない |
| 「`cargo test` が成功しました」 | `#[ignore]` のテストは実行していない |
| 「`cargo test -- --include-ignored` が手元（Linux、rustc 1.100.1）で10件成功しました」 | 契約の全件。ただし他の OS とバージョンは確かめていない |
| 「CI が緑です」 | CI がどの手順を、どの条件で実行したかによる |

最後の行には注意が要ります。この講座のリポジトリの GitHub Actions は、`develop` と `main` へのプルリクエストでだけ動きます。作業ブランチに push しただけでは CI は動かず、緑の表示も出ません。CI の設定を読まずに「CI が通った」と書くと、実行されていない検証を成功と報告することになります。

報告には、次の項目を入れます。

- 対象の版：ブランチ名とコミットの短い ID。
- 環境：OS、rustc のバージョン（`rustc --version`）。
- 実行したコマンド：`--include-ignored` などの指定も省かずに書く。
- 結果：成功・失敗・ignored の件数。失敗があればテスト名。
- 確かめていないこと：実行していない経路、試していない環境、読んでいないファイル。

最後の「確かめていないこと」は、第11回の依頼文でAIに返してもらうよう頼んだものと同じです。AIに求めることは、自分の報告にも求めます。

```text
対象：docs/fail-on（a1b2c3d）
環境：Linux x86_64、rustc 1.100.1
実行：cargo test --locked -- --include-ignored
結果：requirements 10件成功、regressions 2件成功、単体テスト 5件成功、0件失敗、0件 ignored
確かめていないこと：Windows での終了コード、--timeout-ms と --mode rayon の組み合わせ
```

よくある誤解は、確かめていないことを書くと報告の価値が下がると思い込むことです。読み手は、報告を根拠に統合やリリースを判断します。確かめていない範囲が書いてあれば、読み手はそこを自分で確かめるか、リスクとして受け入れるかを選べます。書いていなければ、確かめたものとして扱われます。

## 13. 配布コードを読む

今回の配布物は、次のとおりです。

| 場所 | 中身 |
| --- | --- |
| [exercises/starter/src/gate.rs](../exercises/starter/src/gate.rs) | AIが書いた判定。不具合が二つと、同じ誤解から作られた単体テストがある |
| [exercises/starter/tests/requirements.rs](../exercises/starter/tests/requirements.rs) | 第11回と同じ凍結した契約（sha256 も同じ） |
| [examples/proposals](../examples/proposals) | 第11回の starter に当てる三つの差分 |
| [examples/demo/src/bin/minimize.rs](../examples/demo/src/bin/minimize.rs) | 行単位で反例を縮める例 |
| [solutions/reference/tests/regressions.rs](../solutions/reference/tests/regressions.rs) | 最小の反例から作った回帰テスト |

starter の `gate.rs` の残りの部分（`Verdict`、`exit_code`、`judge` の「指定がなければ `Pass`」）は、第11回の完成例と同じです。`main.rs`・`app.rs`・`cli.rs` も第11回の完成例と同じなので、直す場所は `gate.rs` だけです。

`app.rs` の `run` は、読み込み・出力・判定の順に処理します。

```rust
pub fn run(args: &Args, out: &mut dyn Write) -> anyhow::Result<Verdict> {
    let parsed = merge(load_all(args)?);
    report(args, &parsed, out)?;
    Ok(judge(&parsed, args.fail_on.map(Level::from)))
}
```

`load_all` の `?` で読み込みの失敗が `Err` になると、`report` と `judge` には進みません。`main` では `?` がその `Err` を `anyhow` に渡し、終了コード1で終わります。これが「読み込みの失敗（1）が判定（3）に優先する」という ADR-0001 の決定を実現している部分です。exit-early の差分は、この順序のうち `report` と `judge` を入れ替えていました。

`main.rs` は、判定を終了コードに変えます。

```rust
let verdict = app::run(&args, &mut out)?;
out.flush()?;
if let Verdict::Fail { level, count } = verdict {
    eprintln!("logsum: {} 以上の記録が {count} 件あります", level.label());
}
Ok(ExitCode::from(verdict.exit_code()))
```

`flush` を判定より先に呼ぶのは、出力の失敗（たとえばパイプの相手が先に終わった場合）を終了コード1として報告するためです。`flush` に失敗したのに終了コード3を返すと、CI の利用者は「ERROR があった」と読み、出力が欠けたことに気づきません。

## 14. テストは何を確かめているか

今回、starter と完成例で実行するテストは三種類です。

| ファイル | 種類 | 件数 | 確かめること |
| --- | --- | --- | --- |
| `tests/requirements.rs` | 凍結した契約 | 10（うち4件 ignored） | 利用者から見た振る舞い。第11回と同じ |
| `src/gate.rs` の `mod tests` | 単体テスト | 3 | 内部の設計。starter のものは誤った期待値を含む |
| `tests/regressions.rs` | 回帰テスト | 2（完成例のみ） | 見つけた不具合が戻らないこと |
| `tests/lesson03.rs` から `lesson10.rs` | 過去の回の要求 | 各10 | 第3〜10回の振る舞いを壊していないこと |

starter の初期状態は、`cargo test --test requirements` で5件成功・1件失敗・4件保留です。`--include-ignored` を付けると、8件成功・2件失敗になります。単体テストはすべて成功します（これが「同じ誤解から作られたテスト」の印です）。

完成例では、`cargo test --locked -- --include-ignored` で、すべてのテストが成功します。

## 15. 演習と事後課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。

1. 三つの提案を、第11回の starter の別々の複製に当て、凍結した契約を `--include-ignored` 付きで実行する。結果を第3節の表と照らし、提案ごとに採否と理由を一文で書く。
2. starter の `cargo test --test requirements` を実行し、失敗の出力から推測を一つ立てる。
3. 推測を確かめる最小の入力を作る。`minimize` の例を参考に、自分で縮めてもよい。
4. `gate.rs` の不具合を一つずつ直し、そのたびに契約を実行する。単体テストの誤った期待値も要求に合わせて直す。
5. 最小の反例を `tests/regressions.rs` に回帰テストとして置く。

```sh
cd lectures/12-ai-verification-and-debugging/exercises/starter
cargo test --locked --test requirements higher_levels_also_count
```

診断例は三つです。

一つ目の [rejected.rs](../examples/diagnostics/rejected.rs) は、`Result<Vec<u32>, ()>` を返す関数の戻り値に、そのまま `.len()` を呼んでいるため E0599（メソッドが見つからない）になります。`Result` には `len` がありません。`Vec` の `len` を呼ぶには、先に `?` か `match` で `Ok` の中身を取り出します。「失敗しうる」という情報を型が呼び出し側に強制している例で、AIが生成したコードでも、この種の取り違えはコンパイラが見つけます。

二つ目の [moved_by_dbg.rs](../examples/diagnostics/moved_by_dbg.rs) は、第10節の `dbg!` で観察しようとして、コードを壊す例です。

```rust,compile_fail,E0382
fn main() {
    let records = vec!["INFO|a".to_string(), "ERROR|b".to_string()];
    dbg!(records);
    println!("{}", records.len());
}
```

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

`dbg!` は受け取った値をそのまま返すマクロです。値を渡すと、所有権が `dbg!` に移ります。観察には `dbg!(&records)` と参照を渡します。

三つ目の [missing_partial_ord.rs](../examples/diagnostics/missing_partial_ord.rs) は、第12回の不具合（`==` で比べていた）を `>=` に直したところで止まる例です。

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

`Level` が derive しているのは `PartialEq` だけなので、大小を比べる手段がありません。`#[derive(PartialEq, PartialOrd)]` にすると、variant の宣言順（`Info < Warn < Error`）で比べられるようになります。順序が宣言順で決まるので、variant の並びを入れ替えると判定も変わります。

コンパイラが見つけない種類の誤りもあります。`==` と `>=` の取り違えや、数えるべきでないものを数える誤りです。これを見つけるのが、今回のテストと反例の役割です。

事後課題は、`--include-ignored` で全件を通すことと、三つの提案の検証報告を書くことです。詳細は [事後課題](../assignments/homework.md) にあります。

## 16. まとめと次回

今回の要点は四つです。

- AIの説明は根拠になりません。版・環境・コマンド・結果をそろえた観察が根拠になります。採用の判断は、凍結した契約を `--include-ignored` まで含めて実行した結果で行います。
- テストの期待値が実装の出力から作られていると、同じ誤りを見逃します。期待値は要求から来ている必要があります。
- テストが落ちたら、失敗の出力を読み、推測を一つ立て、反例を小さくして確かめます。最小の反例は、凍結した契約とは別のファイルに回帰テストとして残します。
- テストと Lint がすべて通っても、差分を一行ずつ読んで理由を説明できるかを確かめる作業は残ります。

今回扱わなかったものもあります。デバッガ（`rust-gdb`・`rust-lldb`・IDE のデバッガ）の操作、プロパティベーステストの道具（proptest など）、性能の測定（`cargo bench` やプロファイラ）は、この講座の範囲外です。

次回は、検証の結果をレビューの判定にまとめ、統合とリリースへ進みます。三つの提案に第6節で付けた判定（不採用・不採用・修正を求めて再提出）を、T-RDE の六つの観点で書き直します。また、JSON 出力に判定の結果を加える要求に応えて、凍結した契約を ADR に基づいて改訂し、最終成果物として発表します。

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
