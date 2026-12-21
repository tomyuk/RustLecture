# 第13回 講義テキスト：AI協働のレビュー、統合、Sustain

授業時間: 120分 / Rust edition 2024 / rustc 1.100.1

## この回で学ぶこと

いよいよ講座の最終回です。ここまでの二回を振り返ると、第11回では `logsum --fail-on LEVEL` の要求を Manifest と ADR にまとめて契約を凍結し、第12回ではAIの提案三件と、不具合を含んだ実装とを検証しました。今回は、その検証の結果をレビューの判定にまとめ、統合とリリースへと進め、運用に必要な知識を残します。そして最後に、第3回から育ててきた `logsum` を、最終成果物として発表します。

今回の問いは、「AIが関わった変更を、何を根拠に統合し、何を次の開発へ残すか」です。テストが通ったことと、統合してよいこととは、同じではありません。さらに、統合してよいことと、利用者に届けてよいこと、つまりリリースしてよいこととも、同じではありません。それぞれの判断には違う根拠が必要になるので、判断の場面を分けて扱っていきます。

今回は、もう一つ新しい要求が届きます。

> CI のダッシュボードは終了コードしか見ないので、ERROR が何件あったかが分からない。JSON 出力に件数を入れてほしい。

第11回の ADR-0001 は、非目標に「JSON の形式を変えない」と書いていました。ですから、この要求に応えるには、凍結した契約を改訂しなければなりません。第11回で触れたとおり、契約の改訂は、実装を通すために期待値を緩めることとは違います。改訂の理由が要求の側にあり、その理由と以前の契約とを記録に残す、という手順を、今回は実際に一度通してみます。

授業はおおよそ次の表の時間配分で進めます。

![この回で学ぶことの表（列：時間・内容）](figures/tables/table-01.png)

この回を終えると、次のことができるようになります。

- 通常のコードレビューと T-RDE を分け、六つの観点で変更を評価し、四つの判定のどれかを理由とともに選べる。
- 実装の結果や説明が、元の仕様や検証の範囲より強い主張をしていないかを見つけられる。
- 要求の変化に基づいて凍結した契約を改訂し、理由・以前の sha256・変更したテストを記録できる。
- 既存の利用者を壊さない形で出力の形式を拡張し、その互換性をテストで確かめられる。
- 作業PR（作業ブランチから develop）とリリースPR（develop から main）の判断を分け、検証の後に変わった差分の証拠を更新できる。
- リリースノート、運用手順、既知の制約、Follow-up、次の Manifest を Sustain の記録として残せる。

## 1. レビューで何を判断するか

最初に、レビューで何を判断するのかを考えます。Python・Ruby・Java のプロジェクトでプルリクエストのレビューをしてきた人は、「読みやすいか」「テストがあるか」「設計に合っているか」といった点を見てきたはずです。これは今回も変わりません。ただ、AIが関わった変更のレビューでは、それに加えて、「この変更は、元の要求から何を保ち、何を変えたのか」を、はっきりと確かめる必要があります。

なぜかというと、AIの提案は、要求を言い換えたり、補ったり、ときには書き換えたりするからです。第12回の count-rejected がその例でした。この提案は、「読み飛ばした行を数えない」という決定を、「安全側に倒して数える」に書き換えていました。コードとしては読みやすく、テストも一件を除いて通っていました。通常のコードレビューの観点だけで見ていたら、この書き換えを見落としていたかもしれません。

MDES では、この「元の要求との対応」を確かめるレビューを、T-RDE と呼びます。名前は社内標準のものですが、その中身は、「元の要求を、どう保存し、どう変換し、どう補完したのかを確かめる」レビューです。通常のコードレビューと T-RDE は、次の表のように役割を分担します。

![レビューで何を判断するかの表（列：レビュー・見るもの・主な問い）](figures/tables/table-02.png)

この二つは、対立するものではありません。同じ人が、同じプルリクエストで両方を行っても構いません。ただ、それぞれの問いが違うので、記録を分けておくと、後から読み返したときに判断の根拠を追いやすくなります。

ここで、MDES 全体の中で今回の位置を確かめておきます。

![MDES：Sustainから次のManifestへ戻る。Manifest：問題・価値仮説・非目標・条件。Design：代替案・ADR・テスト設計。Evolve：Prototype・Test First・CI。Sustain：監査・統合・運用知識・次の問い](figures/mdes-cycle.png)

図1：MDES：Sustainから次のManifestへ戻る。

MDES の四つの相（Manifest・Design・Evolve・Sustain）は、第11回で紹介しました。第11回で Manifest と Design を、第12回で Evolve の検証を扱いました。今回の T-RDE は、Evolve の最後に行うレビューにあたり、統合とリリースの後に残す記録が Sustain です。図1のように、Sustain で残した問いが、次の Manifest の出発点になります。

## 2. T-RDE の六つの観点

T-RDE の位置がわかったところで、その中身を見ていきます。T-RDE は、六つの観点で変更を評価し、その結果から四つの判定のどれかを選びます。全体の流れを先に図で示しておきます。

![T-RDEは、変更を六つの観点、保存、変換、補完、未解決、逸脱リスク、次回更新で読み、その結果からAccept、Accept with Follow-up、Request Changes、Rejectの四つの判定のどれかを選ぶ。](figures/trde-viewpoints.png)

図2：六つの観点で読んだ結果が、四つの判定のどれになるかを決める。

図2の六つの観点が、それぞれ何を問うものなのかを、`--fail-on` での例とあわせて表にまとめます。

![T-RDE の六つの観点の表（列：観点・問い・--fail-on での例）](figures/tables/table-03.png)

六つの観点のうち、レビューでいちばん見落とされやすいのが「逸脱リスク」です。AIに実装を頼むと、テストを通すために、要求の解釈を少しずつ変えた提案が返ってくることがあります。第12回の starter に入っていた `counts_the_given_level` は、実装の `==` に合わせて期待値を書いていました。こうした「テストに合わせた要求の変更」は、テストがすべて通った後でなければ見つからないので、意識して探す必要があります。

「未解決」も大事な観点です。未解決の欄が空になっているレビューは、たいてい確かめた範囲を広く見積もっています。何も残っていないと書く前に、実行しなかった経路、試していない環境、読んでいないファイルを数えてみてください。第12回で報告の最後に「確かめていないこと」を書いたのと、同じ考え方です。

ここで、よくある誤解に触れておきます。それは、T-RDE は書類を一枚増やすための手続きだと思い込むことです。六つの観点は、レビューのたびに頭の中で行っている判断を、項目に分けて書き出したものにすぎません。書き出しておけば、二人のレビュアーが同じ変更を見て違う判定をしたときに、どの観点で意見が分かれたのかを特定できます。

## 3. 四つの判定と、第12回の提案

六つの観点で読んだら、その結論として判定を一つ選びます。T-RDE の判定は、次の四つのどれかです。

![四つの判定と、第12回の提案の表（列：判定・意味・統合）](figures/tables/table-04.png)

このうち Accept with Follow-up は便利な判定ですが、使い方には注意が必要です。Follow-up に回してよいのは、今回の要求を満たしたうえで残る、独立した問題だけです。要求を満たしていない部分を Follow-up に回してしまうと、未完成の変更が統合されてしまいます。また、Follow-up の Issue には、何を満たせば閉じられるのかという受け入れ条件を書き、担当と時期も決めておきます。受け入れ条件のない Follow-up は、未解決の問題を見えにくくするだけの場所になってしまいます。

この四つの判定を使って、第12回の三つの提案を書き直してみます。

![四つの判定と、第12回の提案の表（列：提案・判定・主な観点・理由）](figures/tables/table-05.png)

exit-early を Request Changes ではなく Reject にしたのは、直す内容が「`process::exit` の行を消す」だけでは済まないからです。判定を出力の後に置くという、設計の全体に戻る必要があります。実際に行を消してみると、残るのは完成例と同じ形で、提案として残るものが何もありません。count-rejected も同じで、その考え方を活かしたいのであれば、第12回で述べたように、別の Manifest として出し直すことになります。

ここにも、よくある誤解があります。それは、テストがすべて通った変更は Accept にすべきだと思い込むことです。extra-clone は契約をすべて満たしていますが、判定は Request Changes です。テストの結果は判定の材料の一つにすぎず、判定そのものではありません。

## 4. 元の仕様より強い主張を見つける

ここまでは、主に差分そのものを見てきました。けれども、レビューで見るべきものは差分だけではありません。プルリクエストの説明、コミットのメッセージ、ドキュメントの文にも、それぞれ主張が含まれています。とくにAIが書いた説明は、実際に確かめた範囲よりも強い言葉を使いがちです。よく見かける説明の文と、それが実際に確かめた範囲、そして書き直した例を並べてみます。

![元の仕様より強い主張を見つけるの表（列：説明の文・確かめた範囲・書き直し）](figures/tables/table-06.png)

表の右の列の書き直しは、どれも元の文より弱く見えるかもしれません。しかし、読み手が判断に使えるのは右の列のほうです。「影響はありません」と書かれてしまうと、読み手は確かめる理由を失います。「測定していない」と書かれていれば、必要に応じて測定を頼めます。

レビュアーの側では、説明の文を一つずつ取り出して、「この文は、どの観察から言えるのか」と問います。第12回で扱った「説明・推測・観察・証拠」の区別を、今度は他の人が書いた文に当てていく作業です。観察に対応しない文が見つかったら、書き直しを求めるか、T-RDE の「未解決」の観点に移します。

ここで、よくある誤解に触れておきます。それは、慎重な言葉づかいは自信のなさの表れだと思い込むことです。確かめた範囲を正確に書くことは、むしろ自分で検証を行ったことの証拠になります。実際に確かめた人ほど、確かめていない部分との境界を、具体的に書けるものです。

## 5. 新しい要求と、契約の改訂

レビューの判断の仕方を見てきたところで、冒頭で予告した新しい要求に取りかかります。まず、改訂の全体像を図で見ておきます。

![第11回の契約は凍結されている。新しい要求が出たら、ADR-0002で改訂の理由と影響を書き、新しい契約を凍結する。frozen.jsonには改訂の番号と、前の契約のsha256を残す。JSONの出力は、fail-onを指定しないときは前と同じで、指定したときだけ項目が増える。](figures/contract-revision.png)

図3：改訂は上書きではなく、前の契約への参照を残した新しい版。既存の利用者の出力は変えない。

図3のとおり、改訂は前の契約を上書きするのではなく、前の契約への参照を残した新しい版を作ることです。そして、既存の利用者の出力は変えません。改めて、届いた要求を見てみます。

> CI のダッシュボードは終了コードしか見ないので、ERROR が何件あったかが分からない。JSON 出力に件数を入れてほしい。

ADR-0001 は非目標に「JSON の形式を変えない」と書いていましたし、契約には `json_output_is_unchanged` というテストがありました。この要求に応えれば、このテストは落ちます。ここで取りうる選択肢は、三つあります。

![新しい要求と、契約の改訂の表（列：選択肢・結果）](figures/tables/table-07.png)

このうち二つ目の選択肢は、第12回まで避けてきた「実装の都合で期待値を変える」ことと、見た目の上では区別がつきません。両者の違いを作るのは、記録です。三つ目の選択肢を選ぶときは、改訂の理由を要求の側、つまり利用者の問題に求め、その判断を ADR に書き、凍結の記録を更新します。

その手順に従って、まず ADR-0002 を書きます。

~~~text
# ADR-0002：--fail-on 指定時に JSON へ判定の件数を加える

## 状況
CI のダッシュボードは終了コードしか表示しない。--fail-on で失敗したジョブの
件数を知るには、ログを開く必要がある。ADR-0001 は非目標に「JSON を変えない」と書いた。

## 決定
--fail-on を指定したときだけ、JSON の末尾に "fail_on":{"level":"ERROR","count":N} を加える。
指定しないときの JSON は、第11回の契約と1バイトも変えない。
件数は終了コードの判定と同じ関数（gate::count_at_least）で数える。

## 検討した代替案
- 常に fail_on を出す（null を含む）：--fail-on を使わない利用者の出力が変わるので却下。
- 標準エラーの文に件数を入れるだけ（現状）：ダッシュボードは標準エラーを読まないので却下。
- 新しいオプション --json-verdict を足す：要求に対して大きすぎる。必要になれば再検討。

## ADR-0001 との関係
ADR-0001 の非目標「JSON を変えない」を、「--fail-on を指定しない JSON を変えない」に改める。
それ以外の決定（終了コード3、出力の後に判定、読み飛ばした行を数えない）は変えない。

## 結果
契約の json_output_is_unchanged を json_reports_fail_on_only_when_given に置き換える。
JSON の項目に依存する利用者のうち、未知の項目を拒む読み手は --fail-on 指定時に影響を受ける。
~~~

「ADR-0001 との関係」の項で、前の決定のどこを改め、どこを変えないのかをはっきり書いているのが、この ADR の要点です。

次に、凍結の記録を更新します。[contracts/frozen.json](../contracts/frozen.json) は、改訂の後、次の項目を持つことになります。

![新しい要求と、契約の改訂の表（列：項目・内容）](figures/tables/table-08.png)

`previous_sha256` があるので、第11回の契約と今回の契約がそれぞれどのファイルを指しているのかを、後から確かめられます。この講座の検証スクリプト（`verify-ai-course.py`）は、第13回の `previous_sha256` が第11回の契約の sha256 と一致していること、そして改訂の理由が書かれていることを確かめています。

なお、今回の改訂では、`threshold_not_reached_exits_0` を授業内から事後課題に移しました。新しいテスト `json_reports_fail_on_only_when_given` を授業内に入れたうえで、授業内の件数を六件に保つためです。移したテストの中身は、第11回から変えていません。

ここにも、よくある誤解があります。それは、凍結した契約は一度決めたら変えられないと思い込むことです。凍結が防いでいるのは、記録のない変更です。要求が変われば、契約も変わります。そのときに、何が変わり、なぜ変わったのかを、変更の前後を比べられる形で残すことが、凍結の役割なのです。

## 6. 既存の利用者を壊さずに出力を広げる

契約を改訂したら、今度はその新しい契約が何を求めているのかを見ていきます。改訂した契約のテストは、二つのことを確かめています。`--fail-on` を指定しない JSON には `fail_on` が含まれないこと、そして指定したときの JSON が、「従来の JSON の末尾に項目を一つ足したもの」と一致することです。

```rust
fn json_reports_fail_on_only_when_given() {
    // 第13回の改訂：--fail-on を指定したときだけ JSON の末尾に "fail_on" を足す。指定しなければ従来どおり。
    let plain = stdout(&logsum(&["app.log", "--format", "json"]));
    assert!(!plain.contains("fail_on"));
    let output = logsum(&["app.log", "--format", "json", "--fail-on", "error"]);
    assert_eq!(output.status.code(), Some(3));
    let expected = plain.trim_end().trim_end_matches('}').to_string()
        + r#","fail_on":{"level":"ERROR","count":3}}"#
        + "\n";
    assert_eq!(stdout(&output), expected);
}
```

このテストの要点は、期待値を「従来の出力の末尾を書き換えたもの」として作っていることです。こうしておけば、従来の項目の順序や値が一つでも変わったとき、このテストは落ちます。項目を足すだけの変更であるということを、テストの形そのもので表しているわけです。

では、項目を足すだけの変更なら、既存の利用者を壊すことはないのでしょうか。実はそれは、利用者がどう読んでいるかによって決まります。Pythonで二種類の読み手を比べてみます。

<!-- compare -->
```python
import json

# 未知の項目を無視する読み手：項目が増えても動き続ける
before = '{"files":1,"error":3,"top":[]}'
after = '{"files":1,"error":3,"top":[],"fail_on":{"level":"ERROR","count":3}}'
for text in (before, after):
    data = json.loads(text)
    print("error =", data["error"])

# 項目の集合を厳密に確かめる読み手：項目が増えると失敗する
EXPECTED = {"files", "error", "top"}
strict_ok = [set(json.loads(t)) == EXPECTED for t in (before, after)]
print("厳密な読み手:", strict_ok)
assert strict_ok == [True, False]
```

Python の `json.loads` で辞書として読み、必要な項目だけを取り出している読み手は、項目が増えても動き続けます。一方、項目の集合を厳密に確かめている読み手は、失敗します。Java の Jackson の場合は、既定の設定（`FAIL_ON_UNKNOWN_PROPERTIES`）で未知の項目を拒むので、`logsum` の JSON を Java の型に読み込んでいる利用者は、`--fail-on` を指定したときに影響を受けます。ADR-0002 の「結果」の項に、この影響を書いておいたのはそのためです。

出力の変化と、読み手の読み方との組み合わせを図にまとめておきます。

![--fail-onを指定しないときの出力は従来と1バイトも変わらず、指定したときだけ末尾にfail_onが加わる。必要な項目だけを読む読み手は項目が増えても動き続けるが、項目の集合を厳密に確かめる読み手は失敗する。](figures/json-readers.png)

図4：項目の追加が互換かどうかは、読み手の読み方で決まる。指定しないときの出力を変えないことで、既存の読み手を守る。

Rubyの場合も見ておきます。

<!-- compare -->
```ruby
require "json"

# Ruby の JSON.parse も Hash を返すので、未知の項目は読み手が無視すれば影響しない
after = '{"files":1,"error":3,"top":[],"fail_on":{"level":"ERROR","count":3}}'
data = JSON.parse(after)
puts "error = #{data["error"]}"

# fetch で読む項目を限定すれば、項目の追加に強い
fail_on = data.fetch("fail_on", nil)
puts fail_on ? "fail_on = #{fail_on["count"]}" : "fail_on なし"
raise "件数が違う" unless fail_on["count"] == 3
```

Ruby の `JSON.parse` も Hash を返すので、未知の項目は、読み手の側で無視していれば影響しません。`fetch` で読む項目を限定しておけば、項目の追加に強い読み方になります。

では、Rust の側ではどう書けばよいでしょうか。`Report` に `Option<(Level, usize)>` の項目を足し、それが `Some` のときだけ JSON に書くようにします。その形を小さな例で確かめてみます。

<!-- standalone -->
```rust
use std::fmt::Write;

struct Report {
    error: usize,
    fail_on: Option<(&'static str, usize)>,
}

fn write_json(report: &Report) -> String {
    let mut out = String::new();
    write!(out, r#"{{"error":{}"#, report.error).unwrap();
    // 指定がないときは何も書かない。従来の利用者の出力は1バイトも変わらない
    if let Some((level, count)) = report.fail_on {
        write!(out, r#","fail_on":{{"level":"{level}","count":{count}}}"#).unwrap();
    }
    out.push('}');
    out
}

fn main() {
    let before = write_json(&Report { error: 3, fail_on: None });
    let after = write_json(&Report { error: 3, fail_on: Some(("ERROR", 3)) });
    println!("{before}\n{after}");
    // 改訂後の出力は、改訂前の出力の末尾の } を除いたものから始まる
    assert!(after.starts_with(before.trim_end_matches('}')));
}
```

最後の `assert!` で、改訂後の出力が、改訂前の出力の末尾の `}` を除いたものから始まっていることを確かめています。

ここで、`"fail_on":null` と書く案もありえますが、これは ADR-0002 で却下しました。`null` であっても項目は一つ増えるので、`--fail-on` を使わない利用者の出力が変わってしまうからです。`Option` の `None` を「項目を書かない」ことに対応させておくと、「指定しない利用者の出力は変えない」という決定が、そのままコードに表れます。

もう一つ、件数を数える関数には、終了コードの判定と同じ `gate::count_at_least` を使います。もし JSON の件数と判定の件数とを別々の式で数えていると、片方だけを直したときに、JSON には「ERROR 0件」と書かれているのに終了コードは3になる、という食い違いが起こりえます。同じ事実は、一か所で数えるようにします。

[examples/demo/src/bin/json_compat.rs](../examples/demo/src/bin/json_compat.rs) は、`logsum` のライブラリを使って、改訂前と改訂後の JSON を並べ、改訂後が改訂前を前置きとして含んでいることを確かめる例です。

ここで、よくある誤解に触れておきます。それは、項目を足すだけの変更は、いつでも後方互換だと思い込むことです。互換かどうかは、出力の側ではなく、読み手の側の読み方で決まります。読み手の読み方をすべて知ることはできないので、ADR には影響を受けうる読み手を書いておき、リリースノートで利用者に知らせます。

## 7. 演習：JSON に fail_on を加える

前の節で見た形を、実際に `logsum` に入れるのが今回の演習です。演習の starter は、第12回の完成例に、改訂した契約を入れたものです。starter を配布した直後の状態では、`cargo test --test requirements` が5件成功・1件失敗・4件保留になります。落ちているのは、前の節で見た `json_reports_fail_on_only_when_given` です。

直す場所は、次の表の二つです。

![演習：JSON に fail_on を加えるの表（列：ファイル・変更）](figures/tables/table-09.png)

`Report` に項目を足すと、`Report` を作っているすべての場所で、単体テストも含めて、コンパイルエラーになります。Rust の構造体リテラルは、すべての項目を書くことを求めるからです。このエラーは、変更の影響を受ける場所の一覧として使えます。Python の `dataclass` に既定値のない項目を足したときや、Java のコンストラクタに引数を足したときと、同じ働きをしてくれるわけです。この点は、第14節の診断例でも確かめます。

一方、テキスト出力（`write_text`）は変えません。ADR-0002 の決定は、JSON だけを対象にしているからです。もしテキスト出力にも件数を出したくなったら、それは別の要求として、Manifest から始めることになります。

AIに実装を頼む場合は、第11回で学んだ依頼文の型を使い、ADR-0002 と改訂した契約を渡します。そして受け取った提案は、第12回の手順で検証し、この回の T-RDE の六つの観点で判定します。三回分の手順が、ここで一つにつながります。

## 8. 検証の後で変えたら、証拠も更新する

演習で変更を作り、それを検証してレビューで Accept と判定したとします。ところが、判定の後で差分が変わることがあります。レビュアーの小さな指摘を直したとき、develop の新しい変更を取り込んだとき、整形をかけ直したとき、などです。このとき、以前の証拠はまだ使えるのでしょうか。

![現在の変更に、現在の証拠があるか。検証した版A：テスト・CI・監査の対象。その後の変更B：追加差分は未確認。必要な更新：Bを対象に検証・レビューを更新](figures/current-evidence.png)

図5：現在の変更に、現在の証拠があるか。

図5が問いかけているのは、「現在の変更に、現在の証拠があるか」ということです。検証の記録は、特定の版、つまり特定のコミットに対するものです。版 A で十件のテストが成功していても、その後の版 B で成功する保証はありません。統合の判断に使う証拠は、統合する版そのものに対するものでなければなりません。

実務では、これを次のように扱います。

- 検証の記録には、対象のコミットの ID を書く。
- レビューの後で差分が変わったら、変わった部分を再レビューし、テストを再実行する。
- 再実行の結果を、新しいコミットの ID とともに記録する。
- どんなに小さな変更でも省略しない。整形をかけただけのつもりでも、意図しない差分が混ざっていることがある。

GitHub のブランチ保護には、「新しいコミットが push されたら承認を取り消す」という設定があります。これは、この原則をツールで強制するための仕組みです。この設定がない場合でも、原則そのものは変わりません。

この判断の仕方を、型で表してみます。

<!-- standalone -->
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Review {
    Accept,
    AcceptWithFollowUp,
    RequestChanges,
    Reject,
}

struct Evidence {
    commit: &'static str,
    review: Review,
}

/// 統合してよいのは、統合する版に対する証拠があり、判定が Accept 系のときだけ。
fn can_merge(head: &str, evidence: &Evidence) -> bool {
    if evidence.commit != head {
        return false; // 別の版の証拠は、この版の証拠にならない
    }
    match evidence.review {
        Review::Accept | Review::AcceptWithFollowUp => true,
        Review::RequestChanges | Review::Reject => false,
    }
}

fn main() {
    let evidence = Evidence { commit: "a1b2c3d", review: Review::Accept };
    assert!(can_merge("a1b2c3d", &evidence));
    // レビューの後に1コミット足しただけでも、証拠は古くなる
    assert!(!can_merge("e4f5a6b", &evidence));
    for review in [Review::AcceptWithFollowUp, Review::RequestChanges, Review::Reject] {
        let merge = can_merge("a1b2c3d", &Evidence { commit: "a1b2c3d", review });
        println!("{review:?}: 統合{}", if merge { "する" } else { "しない" });
    }
}
```

`can_merge` は、まず証拠の対象のコミットが統合しようとしている版と一致しているかを確かめ、一致していなければ、判定の内容にかかわらず統合しません。一致していれば、判定が Accept 系のときだけ統合します。

ここで、`match` が四つの判定をすべて書き並べていることに注目してください。こうしておけば、将来五つ目の判定を足したときに、コンパイラがこの関数を直すべき場所として知らせてくれます。もし `_ => false` とまとめてしまうと、新しい判定は黙って「統合しない」側に入ってしまいます。今回の診断例の一つ（E0004）も、この網羅性の検査を扱っています。

同じような網羅性の検査は、Java にもあります。

<!-- compare -->
```java
public class Main {
    // Java 21 の sealed interface と switch のパターンも、網羅性をコンパイラが検査する
    sealed interface Review permits Accept, RequestChanges, Reject {}
    record Accept() implements Review {}
    record RequestChanges(String reason) implements Review {}
    record Reject(String reason) implements Review {}

    static boolean canMerge(Review review) {
        return switch (review) {
            case Accept a -> true;
            case RequestChanges r -> false;
            case Reject r -> false;
            // permits に型を足すと、ここに case がない限りコンパイルエラーになる
        };
    }

    public static void main(String[] args) {
        System.out.println(canMerge(new Accept()) + " " + canMerge(new Reject("仕様の書き換え")));
        if (!canMerge(new Accept()) || canMerge(new Reject("x"))) throw new IllegalStateException();
    }
}
```

Java 21 の `sealed interface` と `switch` のパターンマッチは、Rust の `enum` と `match` に近い網羅性の検査を行ってくれます。Python の `match` 文には網羅性の検査がないので、mypy や pyright の `assert_never` を使って、型検査器に確かめさせることになります。

## 9. 作業PRとリリースPRを分ける

証拠を版ごとに管理する考え方がわかったところで、統合そのものの流れを見ていきます。MDES では、変更を二段階に分けて統合します。

![作業の統合とリリースを分ける。専用の作業Branch：Issue単位の変更と検証。develop：作業PRをレビューして統合。main：Release PRの審査後にリリース](figures/work-release.png)

図6：作業の統合とリリースを分ける。

図6のように、作業ブランチの変更は作業PRで develop に統合し、develop の内容はリリースPRで main に統合します。二つのプルリクエストの違いを表にまとめます。

![作業PRとリリースPRを分けるの表（列：作業PR・リリースPR）](figures/tables/table-10.png)

表で参照しているもの：[work-pr.md](../../../docs/mdes/templates/work-pr.md)、[release-pr.md](../../../docs/mdes/templates/release-pr.md)

このように二段階に分けるのは、二つの判断が、それぞれ違う根拠を必要とするからです。作業PRでは、「この変更単体が正しいか」を判断します。リリースPRでは、「複数の変更が合わさった状態が、利用者にとって正しいか」を判断します。作業PRを一つずつ Accept していっても、それらを組み合わせたときに問題が出ることがあります。たとえば、`--fail-on` と、別の作業PRで入った新しい出力形式とが組み合わさったときに、新しい形式では判定の件数が出ない、といった問題です。

ですから、リリースPRは、作業PRの繰り返しではありません。作業PRで確かめたことをもう一度確かめるのではなく、統合後の develop に対して、統合によって変わりうることを確かめます。具体的には、統合後の全テストの実行、リリースノートの内容と実際の差分との一致、移行手順が必要かどうかの判断です。

この講座のリポジトリでは、GitHub Actions は develop と main へのプルリクエストでだけ動きます。作業PRを開くと CI が動き、その結果が作業PRの証拠になります。第12回でも述べたとおり、作業ブランチに push しただけでは CI は動かないので、手元のテスト結果だけで「CI が通った」と書かないようにします。

ここにも、よくある誤解があります。それは、作業PRがすべて Accept なら、リリースPRは形式的な手続きにすぎないと思い込むことです。リリースPRで確かめるのは、作業PRでは確かめられなかった組み合わせと、利用者への伝え方です。リリースノートが実際の変更と食い違っていれば、テストがすべて通っていても、利用者は誤った期待を持つことになります。

## 10. Sustain：運用に必要な知識を残す

統合とリリースを終えたら、MDES の最後の相である Sustain の記録を残します。Sustain の目的は、実装した人がいなくなっても、利用者と次の開発者が判断できるようにしておくことです。`--fail-on` のリリースで残す記録は、次の表のとおりです。

![Sustain：運用に必要な知識を残すの表（列：記録・--fail-on での内容）](figures/tables/table-11.png)

このうち運用手順には、終了コードの一覧を必ず入れておきます。

```sh
logsum app.log --fail-on error
case $? in
  0) echo "問題なし" ;;
  1) echo "ログを読めなかった（ファイルがない、形式が壊れている）" ;;
  2) echo "logsum の呼び出し方が誤っている" ;;
  3) echo "ERROR の記録がある" ;;
esac
```

この一覧があれば、CI の設定を書く人は、`logsum` のソースを読まなくても、通知の分け方を決められます。終了コードの意味を一か所にまとめておくことは、第11回で「既存の契約を書き出す」として行った作業を、今度は利用者向けに書き直すことでもあります。

表の最後の項目である「次の Manifest」は、MDES の四つの相が一周して、最初に戻ってくる場所です。Sustain で書いた問いが、次の開発の Manifest の「問題」になります。第10回の総合レビューで作った改善候補の一覧から、第11回の題材を選んだのと同じ流れです。テンプレートは [sustain.md](../../../docs/mdes/templates/sustain.md) にあります。

ここで、よくある誤解に触れておきます。それは、Sustain の記録はリリースの後の片付けだと思い込むことです。運用手順や既知の制約は、利用者がリリースを受け入れるかどうかを判断するために使うものです。リリースノートと同時に用意しておかないと、利用者は判断の材料がないままアップデートすることになってしまいます。

## 11. 最終成果物の発表と相互レビュー

ここまでで、レビュー、統合、Sustain という一連の流れを見てきました。授業の65分から110分は、これを自分の成果物に当てはめる、最終成果物の発表と相互レビューの時間です。最終成果物は、第3回から育ててきた `logsum` に、自分が第11〜13回で加えた変更（`--fail-on` か、自分で選んだ改善候補）を含めたものです。発表の進め方、事前に提出するもの、評価の観点は、[最終成果物の発表と相互レビュー](../assignments/final-presentation.md) にまとめてあります。

発表では、次の四つのことを順に話します。

1. 要求：どの改善候補を選び、Manifest に何を書いたのか。非目標は何か。
2. 設計：ADR で何を決め、何を捨てたのか。所有と借用、失敗の扱い、並行実行のうち、自分の変更が関わるものはどれか。
3. 検証：凍結した契約と回帰テストの結果。AIを使った場合は、その提案をどう検証し、どう判定したのか。
4. 残したもの：既知の制約、Follow-up、次の Manifest。

聞き手は、T-RDE の六つの観点のうち一つを担当し、その観点から質問をします。このとき、「良かった」という感想を述べるのではなく、発表で示された要求と、実際の動作や記録とを照らし合わせた指摘をします。たとえば「保存」の観点を担当しているなら、「`--fail-on` を指定しないときの JSON は、第10回の版と同じですか。それは何で確かめましたか」と尋ねます。

相互レビューで受けた指摘を、すべて採用する必要はありません。発表者は、指摘を T-RDE の判定と同じ形で受け止めます。つまり、今回の要求の範囲で直すもの、Follow-up に切り出すもの、次の Manifest の候補にするもの、そして理由を添えて採用しないもの、に分けて扱います。

## 12. 配布コードを読む

ここで、今回の配布物を確かめておきます。どこに何が置いてあるかは、次の表のとおりです。

![配布コードを読むの表（列：場所・中身）](figures/tables/table-12.png)

表で参照しているもの：[exercises/starter](../exercises/starter)、[contracts/acceptance.rs.in](../contracts/acceptance.rs.in)、[contracts/frozen.json](../contracts/frozen.json)、[examples/demo/src/bin/json_compat.rs](../examples/demo/src/bin/json_compat.rs)、[solutions/reference/src/output.rs](../solutions/reference/src/output.rs)

第7節の演習で直す二つの場所のうち、まず完成例の `app::report` を見てみます。

```rust
let report = Report {
    files: args.paths.len(),
    summary: &summary,
    top: &top,
    // 判定と同じ数え方（gate::count_at_least）を使い、JSON と終了コードが食い違わないようにする。
    fail_on: args.fail_on.map(|arg| {
        let level = Level::from(arg);
        (level, count_at_least(&parsed.records, level))
    }),
};
```

`args.fail_on` は、clap が解析した `Option<LevelArg>` です。これに `Option::map` を使うことで、`Some` のときだけ件数を数えています。`None` のときは何も数えず、JSON にも何も書かれません。第6節で見た「`None` なら書かない」という形が、ここでそのまま使われています。

もう一つの場所、`write_json` の末尾は次のとおりです。

```rust
write!(out, "]")?;
// 第13回の契約改訂：--fail-on を指定したときだけ項目を足す。指定しない利用者の出力は変えない。
if let Some((level, count)) = report.fail_on {
    write!(out, r#","fail_on":{{"level":"{}","count":{count}}}"#, level.label())?;
}
writeln!(out, "}}")
```

ここで使っている `r#"..."#` は raw 文字列で、中の `"` をエスケープせずにそのまま書けます。また、`write!` の書式文字列の中では `{` と `}` が特別な意味を持つので、JSON の波括弧は `{{` と `}}` のように二重にして書いています。

## 13. テストは何を確かめているか

配布コードを読んだので、それを確かめるテストのほうも見ておきます。改訂した契約の十件は、次の表のとおりです。第5節で述べた改訂での扱いも、あわせて示しています。

![テストは何を確かめているかの表（列：テスト・段階・改訂での扱い）](figures/tables/table-13.png)

完成例には、この契約のほかにも、第12回の回帰テスト（`tests/regressions.rs`）、`gate.rs` と `output.rs` の単体テスト、そして第3〜10回の要求のテストが入っています。このうち `output.rs` の単体テスト `json_with_fail_on` は、`write_json` が `fail_on` を正しい位置に書いていることを、CLI を通さずに確かめるものです。

## 14. 演習と事後課題

ここまでの内容を踏まえて、授業内の演習に取り組みます。演習は、この回の最後の[演習問題](#演習問題)にまとめてあり、次の四つの段階で進めます。

1. 第12回の三つの提案を、T-RDE の六つの観点で評価し、四つの判定のどれかを付ける。
2. ADR-0002 と frozen.json を読み、改訂の前後で契約がどう変わったのかを、`diff` で確かめる。
3. `src/output.rs` と `src/app.rs` を変更して、`json_reports_fail_on_only_when_given` を通す。
4. 自分の変更の作業PRの説明を、テンプレートに沿って書く。

二つ目と三つ目の段階では、次のコマンドが役に立ちます。

```sh
cd lectures/13-ai-review-and-mdes-sustain/exercises/starter
cargo test --locked --test requirements json_reports_fail_on_only_when_given
diff ../../../11-ai-specification-and-delegation/contracts/acceptance.rs.in ../../contracts/acceptance.rs.in
```

演習とあわせて、診断例も三つ用意してあります。どれも、レビューで「契約の改訂がどこへ波及するか」を確かめるときの手掛かりになるものです。

一つ目の [rejected.rs](../examples/diagnostics/rejected.rs) は、検査の結果（通った・失敗した・未実行）を表す `enum` のうち、「通った」しか扱わない `match` を書いたために、E0004 になる例です。第8節で見た網羅性の検査によって、未実行のものを合格として報告しないことを、型で強制している例だといえます。

二つ目の [missing_field.rs](../examples/diagnostics/missing_field.rs) は、ADR-0002 のように構造体へフィールドを足したときに、既存の生成箇所が止まる例です。

```rust,compile_fail,E0063
struct Report {
    files: usize,
    errors: usize,
    fail_on: Option<(&'static str, usize)>,
}

fn main() {
    let report = Report { files: 1, errors: 0 };
    println!("{} {} {:?}", report.files, report.errors, report.fail_on);
}
```

これをコンパイルすると、次のエラーが出ます。

```text
error[E0063]: missing field `fail_on` in initializer of `Report`
  --> examples/diagnostics/missing_field.rs:12:18
   |
12 |     let report = Report { files: 1, errors: 0 };
   |                  ^^^^^^ missing `fail_on`
```

第7節で述べたとおり、フィールドを足すと、それを書いていない生成箇所が、すべてこの診断で止まります。レビューでは、この診断の一覧が、そのまま「改訂の波及先」の一覧になります。既存の箇所には `fail_on: None` を足していきます。外部に公開する型であれば、生成用の関数を用意しておくと、フィールドを足しても呼び出し側を変えずに済みます。

三つ目の [optional_field.rs](../examples/diagnostics/optional_field.rs) は、指定したときだけ存在する項目を、いつでも存在するかのように扱ってしまった例です。

```rust,compile_fail,E0308
struct Report {
    fail_on: Option<(&'static str, usize)>,
}

fn main() {
    let report = Report { fail_on: Some(("ERROR", 2)) };
    let (level, count) = report.fail_on;
    println!("{level} {count}");
}
```

これをコンパイルすると、次のエラーが出ます。

```text
error[E0308]: mismatched types
  --> examples/diagnostics/optional_field.rs:11:9
   |
11 |     let (level, count) = report.fail_on;
   |         ^^^^^^^^^^^^^^   -------------- this expression has type `Option<(&str, usize)>`
   |         |
   |         expected `Option<(&str, usize)>`, found `(_, _)`
```

`fail_on` は `--fail-on` を指定したときだけ存在する項目なので、型は `Option` になっています。直し方は、`if let Some((level, count)) = report.fail_on { ... }` と書くことで、`None` のときは JSON にこの項目を出しません。エラーの `help:` は `let Some((level, count)) = ...` という書き方を示しますが、これは `let ... else` で「ないとき」の処理を書かなければ通りません。つまり、「ないとき」の扱いを書かずに済ませることを、型が許さないのです。

授業の後に取り組む事後課題は、保留にしてある四件のテストを通すことと、最終成果物の Sustain の記録、すなわちリリースノート・運用手順・既知の制約・Follow-up・次の Manifest を提出することです。詳しくは [事後課題](../assignments/homework.md) にあります。

## 15. 講座のまとめ

最後に、講座全体を振り返っておきます。この講座では、第1〜10回で Rust の言語と標準ライブラリを、第11〜13回で AI と協働する開発の進め方を学びました。そしてそのどちらでも、同じ `logsum` を題材にしてきました。各回で `logsum` に何を加え、そこでどんな Rust の考え方を学んだのかを、表にまとめます。

![講座のまとめの表（列：回・logsum に加えたもの・主な Rust の考え方）](figures/tables/table-14.png)

表を見渡すと、Rust の型と所有権が、多くの誤りをコンパイルの時点で見つけてくれることがわかります。けれども、第11〜13回で扱った誤り、つまり `==` と `>=` の取り違え、決定の書き換え、出力の前の終了、理由のない複製は、どれもコンパイラには見つけられないものでした。それを見つけるのは、要求から独立して書いた契約と、差分を読んで理由を問うレビューです。AIがコードを書く速さが上がれば上がるほど、この二つの価値は高まっていきます。

一方で、この講座では扱わなかったものもあります。実際の GitHub Actions のワークフローの書き方、ブランチ保護の設定、セマンティックバージョニングによる版の付け方、crates.io への公開などは、この講座の範囲外です。ただ、Sustain の記録の書き方は、これらの道具を使う場合にも、そのまま役立つはずです。

## 一次資料

- [GitHub Docs: About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)：必須のレビュー、新しいコミットでの承認の取り消し、必須のステータスチェック。
- [GitHub Docs: Events that trigger workflows（pull_request）](https://docs.github.com/en/actions/writing-workflows/choosing-when-your-workflow-runs/events-that-trigger-workflows#pull_request)：プルリクエストで CI が動く条件。
- [Keep a Changelog](https://keepachangelog.com/ja/1.1.0/)：リリースノートの項目の分け方（Added・Changed・Fixed など）。
- [Semantic Versioning 2.0.0](https://semver.org/lang/ja/)：後方互換な追加と、互換性を壊す変更の区別。
- [The Rust Reference: Struct expressions](https://doc.rust-lang.org/reference/expressions/struct-expr.html)：構造体リテラルがすべての項目を求めること。
- [std::option::Option::map](https://doc.rust-lang.org/std/option/enum.Option.html#method.map)：`Some` のときだけ値を変換する。
- [Rust Compiler Error Index: E0004](https://doc.rust-lang.org/error_codes/E0004.html)：網羅されていない `match` の説明。
- [Architecture Decision Records（adr.github.io）](https://adr.github.io/)：ADR の改訂と置き換え（superseded）の扱い。

## 添付標準との対応

この本文で使った T-RDE の六つの観点と四つの判定、作業PRとリリースPRの区別、Sustain の記録は、社内標準 [MDES マニフェストの参照コピー](../../../docs/standards/zyx-mdes-manifest.md) の16章（T-RDE）、17章（Pull Request）、19章（develop・main 統合条件）、20章（ADR）、24章（Release）、25章（Definition of Done）に対応します。演習に必要な定義は本文の第2・3・5・9・10節に書いたので、標準を読まなくても進められます。この回の四相の扱いは [mdes.md](../mdes.md) にまとめてあります。教材が標準の手順をどこまで実際に運用したか（ブランチ、PR、CI）は、[全体監査](../../../docs/mdes-alignment-audit.md) で資料の有無と区別して記録しています。

## 演習問題

第12回の検証結果を T-RDE の六つの観点と四つの判定にまとめ、新しい要求（JSON に件数を入れたい）に基づいて凍結した契約を ADR-0002 で改訂する。`logsum` の JSON に `fail_on` を加え、作業PRとリリースPRの判断、Sustain の記録を書き、最終成果物を発表する。

### 実装の契約

starter は第12回の完成例に、改訂した契約（`contracts/acceptance.rs.in` と同一の `tests/requirements.rs`）を入れたもの。`gate.rs`・`main.rs`・`cli.rs` と回帰テストは第12回と同じ。変更するのは `src/output.rs` と `src/app.rs`。

#### Report と write_json（src/output.rs）

`Report` に `pub fail_on: Option<(Level, usize)>` を足す。`write_json` は `top` の配列を閉じた後、`Some((level, count))` のときだけ `,"fail_on":{"level":"ERROR","count":N}` を書き、最後に `}` と改行を書く。`None` のときの出力は第11回と1バイトも変えない。テキスト出力は変えない。

#### report（src/app.rs）

`report` で `Report` を作るとき、`args.fail_on.map(..)` で `(level, count_at_least(&parsed.records, level))` を渡す。件数は終了コードの判定と同じ関数で数え、JSON と終了コードが食い違わないようにする。

### 進め方

1. 第12回の三つの提案を、T-RDE の六つの観点で評価し、四つの判定（Accept・Accept with Follow-up・Request Changes・Reject）のどれかを理由とともに付ける。
2. 本文第5節の ADR-0002 と contracts/frozen.json を読み、第11回の契約との差分を `diff` で確かめる。
3. `cargo test --locked --test requirements` を実行する。初期状態は check 成功、test は5件成功・1件失敗・4件保留（`json_reports_fail_on_only_when_given` が失敗）。
4. `Report` に項目を足し、コンパイルエラーが示す場所（単体テストを含む）をすべて直す。
5. `write_json` と `report` を変更し、改訂した契約を通す。
6. examples/diagnostics/ の三つの診断例の可否を先に予測し、実行して照合する。
7. 自分の変更の作業PRの説明を、docs/mdes/templates/work-pr.md に沿って書く。

凍結した契約の削除・無効化・書き換えでは完了としない。

### 提出

三つの提案の T-RDE と判定、変更のコード、作業PRの説明、診断の予測と修正、実行結果。事後課題は[詳細](../assignments/homework.md)を参照する。
