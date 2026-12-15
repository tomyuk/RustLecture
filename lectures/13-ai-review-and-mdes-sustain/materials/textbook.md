# 第13回 講義テキスト：AI協働のレビュー、統合、Sustain

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改訂: 2026-12-14 / 120分 / Rust edition 2024 / rustc 1.100.1

[教材案内](../README.md) / [シラバス](../syllabus.md) / [ハンズオン](hands-on.md) / [演習](../exercises/README.md)

## この回で学ぶこと

講座の最終回です。第11回で `logsum --fail-on LEVEL` の要求を Manifest と ADR にまとめて契約を凍結し、第12回でAIの提案三件と不具合を含む実装を検証しました。今回は、その結果をレビューの判定にまとめ、統合とリリースへ進め、運用に必要な知識を残します。最後に、第3回から育ててきた `logsum` を最終成果物として発表します。

今回の問いは「AIが関わった変更を、何を根拠に統合し、何を次の開発へ残すか」です。テストが通ったことと、統合してよいことは同じではありません。統合してよいことと、利用者に届けてよいこと（リリース）も同じではありません。それぞれの判断に必要な根拠が違うので、判断の場面を分けて扱います。

今回はもう一つ、新しい要求が届きます。

> CI のダッシュボードは終了コードしか見ないので、ERROR が何件あったかが分からない。JSON 出力に件数を入れてほしい。

第11回の ADR-0001 は、非目標に「JSON の形式を変えない」と書きました。この要求に応えるには、凍結した契約を改訂する必要があります。契約の改訂は、実装を通すために期待値を緩めることとは違います。要求の側に理由があり、その理由と以前の契約を記録に残す手順を、実際に一度通します。

| 時間 | 内容 |
| --- | --- |
| 0〜10分 | T-RDE の六つの観点と四つの判定。第12回の提案三件を判定し直す |
| 10〜25分 | 新しい要求と契約の改訂：ADR-0002、frozen.json の改訂記録 |
| 25〜50分 | 演習：JSON に `fail_on` を加え、改訂した契約を通す |
| 50〜65分 | 作業PRとリリースPR、検証の後の変更、Sustain の記録 |
| 65〜110分 | 最終成果物の発表と相互レビュー |
| 110〜120分 | 次の Manifest と講座の振り返り |

この回を終えると、次のことができるようになります。

- 通常のコードレビューと T-RDE を分け、六つの観点で変更を評価し、四つの判定のどれかを理由とともに選べる。
- 実装の結果や説明が、元の仕様や検証の範囲より強い主張をしていないかを見つけられる。
- 要求の変化に基づいて凍結した契約を改訂し、理由・以前の sha256・変更したテストを記録できる。
- 既存の利用者を壊さない形で出力の形式を拡張し、その互換性をテストで確かめられる。
- 作業PR（作業ブランチから develop）とリリースPR（develop から main）の判断を分け、検証の後に変わった差分の証拠を更新できる。
- リリースノート、運用手順、既知の制約、Follow-up、次の Manifest を Sustain の記録として残せる。

## 1. レビューで何を判断するか

Python・Ruby・Java のプロジェクトでプルリクエストのレビューをしてきた人は、「読みやすいか」「テストがあるか」「設計に合っているか」を見てきたはずです。それは今回も変わりません。AIが関わった変更のレビューでは、それに加えて「この変更は、元の要求から何を保ち、何を変えたか」を明示的に確かめます。

AIの提案は、要求を言い換え、補い、ときに書き換えます。第12回の count-rejected は、「読み飛ばした行を数えない」という決定を「安全側に倒して数える」に書き換えていました。コードとしては読みやすく、テストも一件を除いて通りました。通常のコードレビューの観点だけでは、この書き換えを見落とす可能性があります。

MDES では、この「元の要求との対応」を確かめるレビューを T-RDE と呼びます。名前は社内標準のものですが、内容は「元の要求を、どう保存・変換・補完したかを確かめる」レビューです。通常のコードレビューと T-RDE は、次のように分担します。

| レビュー | 見るもの | 主な問い |
| --- | --- | --- |
| コードレビュー | 差分そのもの | 読みやすいか、誤りはないか、規約に合うか、テストはあるか |
| T-RDE | 差分と、元の Manifest・ADR・契約の対応 | 何を保ち、何を変えたか。変えたことに理由と記録はあるか |

二つは対立するものではありません。同じ人が同じプルリクエストで両方を行ってかまいません。ただ、問いが違うので、記録を分けておくと後から読み返したときに判断の根拠が追えます。

![MDES：Sustainから次のManifestへ戻る。Manifest：問題・価値仮説・非目標・条件。Design：代替案・ADR・テスト設計。Evolve：Prototype・Test First・CI。Sustain：監査・統合・運用知識・次の問い](figures/mdes-cycle.png)

MDES の四相（Manifest・Design・Evolve・Sustain）は、第11回で紹介しました。第11回で Manifest と Design、第12回で Evolve の検証を扱いました。今回の T-RDE は Evolve の最後のレビューにあたり、統合とリリースの後の記録が Sustain です。Sustain で残した問いが、次の Manifest の出発点になります。

## 2. T-RDE の六つの観点

T-RDE は、次の六つの観点で変更を評価します。

| 観点 | 問い | `--fail-on` での例 |
| --- | --- | --- |
| 保存 | 元の要求・契約のうち、変えずに保ったものは何か | 終了コード0・1・2、テキスト出力、`--fail-on` なしの JSON |
| 変換 | 構造や表現を変えたものは何か。互換性への影響は | `main` の戻り値を `Result<ExitCode>` に変えた。利用者から見た振る舞いは同じ |
| 補完 | 元の要求になかったが加えたものは何か | 終了コード3、`gate.rs`、回帰テスト2件 |
| 未解決 | 確かめていないこと、決めていないことは何か | Windows での終了コード、CI サービスごとの表示 |
| 逸脱リスク | コンパイルやテストの都合で、要求を変えていないか | 読み飛ばした行を数える案（ADR-0001 で却下）が紛れ込んでいないか |
| 次回更新 | 次の回や Follow-up で確かめる具体的な問い | 件数のしきい値（`--fail-on error:3` のような形）は必要か |

六つのうち、レビューで最も見落とされやすいのが「逸脱リスク」です。AIに実装を頼むと、テストを通すために要求の解釈を少しずつ変えた提案が返ってくることがあります。第12回の starter の `counts_the_given_level` は、実装の `==` に合わせて期待値を書いていました。こうした「テストに合わせた要求の変更」は、テストが全部通った後でしか見つからないので、意識して探します。

「未解決」も大事な観点です。未解決が空欄のレビューは、たいてい確かめた範囲を広く見積もっています。何も残っていないと書く前に、実行しなかった経路、試していない環境、読んでいないファイルを数えます。

よくある誤解は、T-RDE は書類を一枚増やす手続きだと思い込むことです。六つの観点は、レビューのたびに頭の中で行っている判断を、項目に分けて書き出したものです。書き出すと、二人のレビュアーが同じ変更を見て違う判定をしたときに、どの観点で意見が分かれたかを特定できます。

## 3. 四つの判定と、第12回の提案

T-RDE の結論は、次の四つの判定のどれかです。

| 判定 | 意味 | 統合 |
| --- | --- | --- |
| Accept | 要求を満たし、残る問題もない | する |
| Accept with Follow-up | 要求は満たす。残る問題を別の Issue に切り出し、その受け入れ条件を書く | する |
| Request Changes | 修正すれば受け入れられる。直す内容が具体的に言える | しない（再提出を待つ） |
| Reject | この方向では受け入れない。要求か設計に戻る | しない |

Accept with Follow-up は便利な判定ですが、使い方に注意が要ります。Follow-up に回してよいのは、今回の要求を満たしたうえで残る、独立した問題だけです。要求を満たしていない部分を Follow-up に回すと、未完成の変更が統合されます。Follow-up の Issue には、何を満たせば閉じられるかという受け入れ条件を書き、担当と時期を決めます。受け入れ条件のない Follow-up は、未解決の問題を見えにくくする場所になります。

第12回の三つの提案を、T-RDE の判定で書き直します。

| 提案 | 判定 | 主な観点 | 理由 |
| --- | --- | --- | --- |
| exit-early | Reject | 保存・逸脱リスク | 出力の前に終了し、レポートを保つという要求を壊す。ADR-0001 の判定の位置を覆す |
| count-rejected | Reject | 逸脱リスク | 読み飛ばした行を数えないという決定を書き換える。要求として検討するなら新しい Manifest |
| extra-clone | Request Changes | 補完 | 契約はすべて満たす。理由のない複製（`to_vec`）を消せば Accept |

exit-early を Request Changes ではなく Reject にしたのは、直す内容が「`process::exit` の行を消す」だけでは済まず、判定を出力の後に置くという設計全体に戻る必要があるからです。実際、行を消すと残るのは完成例と同じ形で、提案として残るものがありません。count-rejected も同じで、考え方を活かすなら別の Manifest として出し直すことになります。

よくある誤解は、テストがすべて通った変更は Accept にすべきだと思い込むことです。extra-clone は契約をすべて満たしますが、Request Changes です。テストの結果は判定の材料の一つで、判定そのものではありません。

## 4. 元の仕様より強い主張を見つける

レビューで見るのは差分だけではありません。プルリクエストの説明、コミットのメッセージ、ドキュメントの文にも主張が含まれています。AIが書いた説明は特に、確かめた範囲より強い言葉を使いがちです。

| 説明の文 | 確かめた範囲 | 書き直し |
| --- | --- | --- |
| 「すべての読み込み経路で正しく動作します」 | `every_load_path_agrees` を実行していない | 「順次の読み込みで契約の6件を確かめた。`--mode` と `--timeout-ms` は未実行」 |
| 「互換性に影響はありません」 | テキスト出力だけ確かめた | 「テキスト出力は変わらない。JSON は `--fail-on` 指定時に項目が増える」 |
| 「CI が通っています」 | 作業ブランチへの push のみ（CI は動いていない） | 「手元で `cargo test -- --include-ignored` が成功。CI は PR で実行予定」 |
| 「パフォーマンスへの影響はありません」 | 測定していない | 「測定していない。判定は記録を一度走査するだけ」 |

右の列の書き直しは、どれも元の文より弱く見えます。しかし、読み手が判断に使えるのは右の列です。「影響はありません」と書かれると、読み手は確かめる理由を失います。「測定していない」と書かれていれば、必要なら測定を頼めます。

レビュアーの側では、説明の文を一つずつ取り出し、「この文は、どの観察から言えるか」を問います。第12回の「説明・推測・観察・証拠」の区別を、他の人の文に当てる作業です。観察に対応しない文は、書き直しを求めるか、未解決の観点に移します。

よくある誤解は、慎重な言葉づかいは自信のなさの表れだと思い込むことです。確かめた範囲を正確に書くことは、むしろ検証を自分で行ったことの証拠になります。確かめた人ほど、確かめていない部分の境界を具体的に書けます。

## 5. 新しい要求と、契約の改訂

今回届いた要求をもう一度見ます。

> CI のダッシュボードは終了コードしか見ないので、ERROR が何件あったかが分からない。JSON 出力に件数を入れてほしい。

ADR-0001 は非目標に「JSON の形式を変えない」と書き、契約には `json_output_is_unchanged` がありました。この要求に応えると、このテストは落ちます。ここでの選択肢は三つあります。

| 選択肢 | 結果 |
| --- | --- |
| 要求を断る | 契約は変わらない。利用者の問題は残る |
| テストを消すか緩めて実装する | 契約の意味が記録なしに変わる。次に読む人は、なぜ変わったか分からない |
| 要求に基づいて契約を改訂し、記録を残す | 契約は変わるが、理由と以前の版が追える |

二つ目は、第12回までで避けてきた「実装の都合で期待値を変える」ことと、見た目が区別できません。違いを作るのは記録です。三つ目を選ぶときは、改訂の理由を要求の側（利用者の問題）に求め、その判断を ADR に書き、凍結の記録を更新します。

まず ADR-0002 を書きます。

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

次に、凍結の記録を更新します。[contracts/frozen.json](../contracts/frozen.json) は、改訂後に次の項目を持ちます。

| 項目 | 内容 |
| --- | --- |
| `sha256` | 改訂後の契約の sha256 |
| `revision` | 改訂の番号（2） |
| `previous_sha256` | 第11回で凍結した契約の sha256 |
| `revision_reason` | ADR-0002 の要約。実装を通すための緩和ではないこと |
| `changed_tests` | 置き換えたテストと、段階を移したテスト |

`previous_sha256` があるので、第11回の契約と今回の契約がどのファイルを指すかを後から確かめられます。この講座の検証スクリプト（`verify-ai-course.py`）は、第13回の `previous_sha256` が第11回の契約の sha256 と一致すること、改訂の理由が書かれていることを確かめます。

改訂では、`threshold_not_reached_exits_0` を授業内から事後課題に移しました。新しいテスト `json_reports_fail_on_only_when_given` を授業内に入れ、授業内の件数を六件に保つためです。テストの中身は第11回と変えていません。

よくある誤解は、凍結した契約は一度決めたら変えられないと思い込むことです。凍結が防ぐのは、記録のない変更です。要求が変われば契約も変わります。そのとき、何が変わり、なぜ変わったかを、変更の前後を比べられる形で残すことが凍結の役割です。

## 6. 既存の利用者を壊さずに出力を広げる

改訂した契約のテストは、`--fail-on` を指定しない JSON に `fail_on` が含まれないことと、指定したときの JSON が「従来の JSON の末尾に項目を一つ足したもの」に一致することを確かめます。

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

期待値を「従来の出力の末尾を書き換えたもの」として作っているのがこのテストの要点です。従来の項目の順序や値が一つでも変われば、このテストは落ちます。項目を足すだけの変更であることを、テストの形で表しています。

項目を足す変更が既存の利用者を壊さないかは、利用者の読み方によります。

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

Python の `json.loads` で辞書として読み、必要な項目だけを取り出す読み手は、項目が増えても動き続けます。項目の集合を厳密に確かめる読み手は失敗します。Java の Jackson は、既定の設定（`FAIL_ON_UNKNOWN_PROPERTIES`）で未知の項目を拒むので、`logsum` の JSON を Java の型に読み込んでいる利用者は、`--fail-on` を指定したときに影響を受けます。ADR-0002 の「結果」に、この影響を書いたのはそのためです。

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

Rust の側では、`Report` に `Option<(Level, usize)>` の項目を足し、`Some` のときだけ JSON に書きます。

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

`null` を書く案（`"fail_on":null`）は ADR-0002 で却下しました。`null` でも項目は一つ増えるので、`--fail-on` を使わない利用者の出力が変わります。`Option` の `None` を「項目を書かない」に対応させると、「指定しない利用者の出力は変えない」という決定がそのままコードに現れます。

件数を数える関数は、終了コードの判定と同じ `gate::count_at_least` を使います。JSON の件数と判定の件数を別々の式で数えると、片方だけを直したときに、JSON には「ERROR 0件」と書かれているのに終了コードが3になる、という食い違いが起こりえます。同じ事実は一か所で数えます。

[examples/demo/src/bin/json_compat.rs](../examples/demo/src/bin/json_compat.rs) は、`logsum` のライブラリを使って改訂前と改訂後の JSON を並べ、改訂後が改訂前を前置きとして含むことを確かめる例です。

よくある誤解は、項目を足すだけの変更は常に後方互換だと思い込むことです。互換かどうかは、出力の側ではなく、読み手の側の読み方で決まります。読み手の読み方をすべて知ることはできないので、ADR に影響を受けうる読み手を書き、リリースノートで知らせます。

## 7. 演習：JSON に fail_on を加える

演習の starter は、第12回の完成例に、改訂した契約を入れたものです。初期状態では、`cargo test --test requirements` が5件成功・1件失敗・4件保留になります。落ちるのは `json_reports_fail_on_only_when_given` です。

直す場所は二つです。

| ファイル | 変更 |
| --- | --- |
| `src/output.rs` | `Report` に `fail_on: Option<(Level, usize)>` を足し、`write_json` で `Some` のときだけ末尾に書く |
| `src/app.rs` | `report` で `Report` を作るときに、`args.fail_on` から `(level, count_at_least(..))` を作って渡す |

`Report` に項目を足すと、`Report` を作っているすべての場所（単体テストを含む）でコンパイルエラーになります。Rust の構造体リテラルは、すべての項目を書くことを求めるからです。このエラーは、変更の影響を受ける場所の一覧として使えます。Python の `dataclass` に既定値なしの項目を足したときや、Java のコンストラクタに引数を足したときと同じ働きです。

テキスト出力（`write_text`）は変えません。ADR-0002 の決定は JSON だけを対象にしているからです。テキスト出力にも件数を出したくなったら、それは別の要求として Manifest から始めます。

AIに実装を頼む場合は、第11回の依頼文の型を使い、ADR-0002 と改訂した契約を渡します。受け取った提案は、第12回の手順で検証し、この回の T-RDE の六つの観点で判定します。

## 8. 検証の後で変えたら、証拠も更新する

レビューで Accept と判定した後に、差分が変わることがあります。レビュアーの小さな指摘を直した、develop の新しい変更を取り込んだ、整形をかけ直した、などです。

![現在の変更に、現在の証拠があるか。検証した版A：テスト・CI・監査の対象。その後の変更B：追加差分は未確認。必要な更新：Bを対象に検証・レビューを更新](figures/current-evidence.png)

検証の記録は、特定の版（コミット）に対するものです。版 A で十件のテストが成功しても、その後の版 B で成功する保証はありません。統合の判断に使う証拠は、統合する版に対するものである必要があります。

実務では、次のように扱います。

- 検証の記録には、対象のコミットの ID を書く。
- レビューの後に差分が変わったら、変わった部分を再レビューし、テストを再実行する。
- 再実行の結果を、新しいコミットの ID とともに記録する。
- 小さな変更でも省略しない。整形だけのつもりでも、意図しない差分が混ざることがある。

GitHub のブランチ保護には、「新しいコミットが push されたら承認を取り消す」設定があります。これは、この原則をツールで強制する仕組みです。設定がない場合も、原則は同じです。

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

`match` が四つの判定をすべて書いているので、将来五つ目の判定を足したときには、コンパイラがこの関数を直す場所として知らせます。`_ => false` とまとめると、新しい判定が黙って「統合しない」側に入ります。今回の診断例（E0004）も、この網羅性の検査を扱います。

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

Java 21 の `sealed interface` と `switch` のパターンマッチは、Rust の `enum` と `match` に近い網羅性の検査を行います。Python の `match` 文には網羅性の検査がないので、mypy や pyright の `assert_never` を使って型検査器に確かめさせます。

## 9. 作業PRとリリースPRを分ける

MDES は、変更を二段階で統合します。

![作業の統合とリリースを分ける。専用の作業Branch：Issue単位の変更と検証。develop：作業PRをレビューして統合。main：Release PRの審査後にリリース](figures/work-release.png)

| | 作業PR | リリースPR |
| --- | --- | --- |
| 向き | 作業ブランチ → develop | develop → main |
| 単位 | 一つの Issue（一つの要求） | リリースに含める複数の作業PR |
| 主な問い | この変更は要求を満たし、develop に入れてよいか | develop の今の状態を、利用者に届けてよいか |
| 必要な記録 | 差分、テスト結果、T-RDE、既知の制約、Follow-up | 含める作業PRの一覧、統合後の検証、リリースノート、移行手順、既知の制約 |
| テンプレート | [work-pr.md](../../../docs/mdes/templates/work-pr.md) | [release-pr.md](../../../docs/mdes/templates/release-pr.md) |

二段階に分ける理由は、二つの判断が違う根拠を必要とするからです。作業PRは「この変更単体が正しいか」を判断します。リリースPRは「複数の変更が合わさった状態が、利用者にとって正しいか」を判断します。作業PRを一つずつ Accept しても、組み合わせたときに問題が出ることがあります。`--fail-on` と、別の作業PRで入った新しい出力形式が組み合わさったとき、新しい形式で判定の件数が出ない、といった問題です。

リリースPRは、作業PRの繰り返しではありません。作業PRで確かめたことをもう一度確かめるのではなく、統合後の develop に対して、統合によって変わりうることを確かめます。統合後の全テストの実行、リリースノートの内容と実際の差分の一致、移行手順が要るかどうかの判断です。

この講座のリポジトリでは、GitHub Actions は develop と main へのプルリクエストでだけ動きます。作業PRを開くと CI が動き、その結果が作業PRの証拠になります。作業ブランチに push しただけでは CI は動かないので、手元のテスト結果だけで「CI が通った」と書かないようにします。

よくある誤解は、作業PRがすべて Accept なら、リリースPRは形式的な手続きだと思い込むことです。リリースPRで確かめるのは、作業PRでは確かめられなかった組み合わせと、利用者への伝え方です。リリースノートが実際の変更と食い違っていれば、テストがすべて通っていても、利用者は誤った期待を持ちます。

## 10. Sustain：運用に必要な知識を残す

リリースの後に残すのが Sustain の記録です。Sustain の目的は、実装した人がいなくても、利用者と次の開発者が判断できるようにすることです。

`--fail-on` のリリースで残す記録は、次のとおりです。

| 記録 | `--fail-on` での内容 |
| --- | --- |
| リリースノート | `--fail-on LEVEL` を追加。LEVEL 以上の記録があれば、レポートを出力した後に終了コード3。JSON には指定時だけ `fail_on` が加わる |
| 運用手順 | CI では `logsum ... --fail-on error` を使う。終了コード1（読めなかった）と3（ERROR があった）を区別して通知する |
| 既知の制約 | `--skip` で読み飛ばした行は数えない。Windows での終了コードの扱いは未検証。未知の項目を拒む JSON の読み手は、指定時に影響を受ける |
| Follow-up | 件数のしきい値（受け入れ条件：`--fail-on error:3` で ERROR が3件以上のときだけ3を返す。担当と時期を決める） |
| 次の Manifest | 「読み飛ばした行の多さでジョブを止めたい」という要求は来ているか。来ていれば、count-rejected の考え方を別の Manifest として検討する |

運用手順には、終了コードの一覧を必ず入れます。

```sh
logsum app.log --fail-on error
case $? in
  0) echo "問題なし" ;;
  1) echo "ログを読めなかった（ファイルがない、形式が壊れている）" ;;
  2) echo "logsum の呼び出し方が誤っている" ;;
  3) echo "ERROR の記録がある" ;;
esac
```

この一覧があれば、CI の設定を書く人は、`logsum` のソースを読まずに通知の分け方を決められます。終了コードの意味を一か所にまとめておくことは、第11回で「既存の契約を書き出す」として行った作業を、利用者向けに書き直すことでもあります。

Sustain の最後の項目「次の Manifest」は、MDES の四相が一周して最初に戻る場所です。Sustain で書いた問いが、次の開発の Manifest の「問題」になります。第10回の総合レビューで作った改善候補の一覧から第11回の題材を選んだのと同じ流れです。テンプレートは [sustain.md](../../../docs/mdes/templates/sustain.md) にあります。

よくある誤解は、Sustain の記録はリリースの後の片付けだと思い込むことです。運用手順と既知の制約は、利用者がリリースを受け入れるかどうかの判断に使います。リリースノートと同時に用意しておかないと、利用者は判断の材料がないままアップデートすることになります。

## 11. 最終成果物の発表と相互レビュー

65分から110分は、最終成果物の発表と相互レビューです。最終成果物は、第3回から育ててきた `logsum` に、自分が第11〜13回で加えた変更（`--fail-on` か、自分で選んだ改善候補）を含めたものです。発表の進め方、事前提出物、評価の観点は [最終成果物の発表と相互レビュー](../assignments/final-presentation.md) にまとめてあります。

発表では、次の四つを話します。

1. 要求：どの改善候補を選び、Manifest に何を書いたか。非目標は何か。
2. 設計：ADR で何を決め、何を捨てたか。所有と借用、失敗の扱い、並行実行のうち、自分の変更が関わるものは何か。
3. 検証：凍結した契約と回帰テストの結果。AIを使った場合は、提案をどう検証し、どう判定したか。
4. 残したもの：既知の制約、Follow-up、次の Manifest。

聞き手は、T-RDE の六つの観点のうち一つを担当し、その観点から質問をします。「良かった」という感想ではなく、発表で示された要求と、実際の動作や記録を照らした指摘をします。たとえば「保存」の担当なら、「`--fail-on` を指定しないときの JSON は、第10回の版と同じですか。何で確かめましたか」と尋ねます。

相互レビューの指摘は、すべてを採用する必要はありません。発表者は、指摘を T-RDE の判定と同じ形で受け止めます。今回の要求の範囲で直すもの、Follow-up に切り出すもの、次の Manifest の候補にするもの、採用しないもの（理由とともに）に分けます。

## 12. 配布コードを読む

今回の配布物は次のとおりです。

| 場所 | 中身 |
| --- | --- |
| [exercises/starter](../exercises/starter) | 第12回の完成例に、改訂した契約を入れたもの |
| [contracts/acceptance.rs.in](../contracts/acceptance.rs.in) | 改訂した契約。starter と完成例の `tests/requirements.rs` と同一 |
| [contracts/frozen.json](../contracts/frozen.json) | 改訂後の sha256、以前の sha256、改訂の理由 |
| [examples/demo/src/bin/json_compat.rs](../examples/demo/src/bin/json_compat.rs) | 改訂前後の JSON を並べて互換性を確かめる例 |
| [solutions/reference/src/output.rs](../solutions/reference/src/output.rs) | `Report` の `fail_on` と `write_json` の完成例 |

完成例の `app::report` は次のとおりです。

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

`args.fail_on` は clap が解析した `Option<LevelArg>` です。`Option::map` で、`Some` のときだけ件数を数えます。`None` のときは何も数えず、JSON にも何も書かれません。

`write_json` の末尾は次のとおりです。

```rust
write!(out, "]")?;
// 第13回の契約改訂：--fail-on を指定したときだけ項目を足す。指定しない利用者の出力は変えない。
if let Some((level, count)) = report.fail_on {
    write!(out, r#","fail_on":{{"level":"{}","count":{count}}}"#, level.label())?;
}
writeln!(out, "}}")
```

`r#"..."#` は raw 文字列で、中の `"` をエスケープせずに書けます。`write!` の書式文字列の中では `{` と `}` が特別な意味を持つので、JSON の波括弧は `{{` と `}}` と二重にします。

## 13. テストは何を確かめているか

改訂した契約の十件は次のとおりです。

| テスト | 段階 | 改訂での扱い |
| --- | --- | --- |
| `without_fail_on_errors_still_exit_0` | 授業内 | 変更なし |
| `fail_on_error_exits_3_after_full_report` | 授業内 | 変更なし |
| `higher_levels_also_count` | 授業内 | 変更なし |
| `parse_failure_wins_over_fail_on` | 授業内 | 変更なし |
| `unknown_level_is_usage_error` | 授業内 | 変更なし |
| `json_reports_fail_on_only_when_given` | 授業内 | 新しく追加（`json_output_is_unchanged` を置き換え） |
| `threshold_not_reached_exits_0` | 事後課題 | 授業内から移動 |
| `skipped_lines_never_count` | 事後課題 | 変更なし |
| `any_file_can_trigger` | 事後課題 | 変更なし |
| `every_load_path_agrees` | 事後課題 | 変更なし |

完成例には、契約のほかに、第12回の回帰テスト（`tests/regressions.rs`）、`gate.rs` と `output.rs` の単体テスト、第3〜10回の要求のテストがあります。`output.rs` の単体テスト `json_with_fail_on` は、`write_json` が `fail_on` を正しい位置に書くことを、CLI を通さずに確かめます。

## 14. 演習と事後課題

授業内の演習は [exercises/README.md](../exercises/README.md) にあります。

1. 第12回の三つの提案を T-RDE の六つの観点で評価し、四つの判定のどれかを付ける。
2. ADR-0002 と frozen.json を読み、改訂前後の契約の差分（`diff`）を確かめる。
3. `src/output.rs` と `src/app.rs` を変更し、`json_reports_fail_on_only_when_given` を通す。
4. 自分の変更の作業PRの説明を、テンプレートに沿って書く。

```sh
cd lectures/13-ai-review-and-mdes-sustain/exercises/starter
cargo test --locked --test requirements json_reports_fail_on_only_when_given
diff ../../../11-ai-specification-and-delegation/contracts/acceptance.rs.in ../../contracts/acceptance.rs.in
```

診断例は三つです。どれも、レビューで「契約の改訂がどこへ波及するか」を確かめる手掛かりになります。

一つ目の [rejected.rs](../examples/diagnostics/rejected.rs) は、検査の結果（通った・失敗した・未実行）を表す `enum` のうち「通った」しか扱わない `match` で、E0004 になります。未実行を合格と報告しないことを、型の網羅性で強制する例です。

二つ目の [missing_field.rs](../examples/diagnostics/missing_field.rs) は、ADR-0002 のように構造体へフィールドを足したとき、既存の生成箇所が止まる例です。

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

```text
error[E0063]: missing field `fail_on` in initializer of `Report`
  --> examples/diagnostics/missing_field.rs:12:18
   |
12 |     let report = Report { files: 1, errors: 0 };
   |                  ^^^^^^ missing `fail_on`
```

フィールドを足すと、それを書いていない生成箇所がすべてこの診断で止まります。レビューでは、この診断の一覧が「改訂の波及先」になります。既存の箇所には `fail_on: None` を足します。外部に公開する型なら、生成用の関数を用意しておくと、フィールドを足しても呼び出し側を変えずに済みます。

三つ目の [optional_field.rs](../examples/diagnostics/optional_field.rs) は、指定したときだけある項目を、いつもあるかのように扱う例です。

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

```text
error[E0308]: mismatched types
  --> examples/diagnostics/optional_field.rs:11:9
   |
11 |     let (level, count) = report.fail_on;
   |         ^^^^^^^^^^^^^^   -------------- this expression has type `Option<(&str, usize)>`
   |         |
   |         expected `Option<(&str, usize)>`, found `(_, _)`
```

`fail_on` は `--fail-on` を指定したときだけある項目なので、型は `Option` です。直し方は `if let Some((level, count)) = report.fail_on { ... }` で、`None` のときは JSON にこの項目を出しません。診断の `help:` は `let Some((level, count)) = ...` を示しますが、これは `let ... else` を書かないと通りません。「ないとき」の扱いを書かずに済ませることを、型が許さないのです。

事後課題は、保留の四件を通すことと、最終成果物の Sustain の記録（リリースノート・運用手順・既知の制約・Follow-up・次の Manifest）を提出することです。詳細は [事後課題](../assignments/homework.md) にあります。

## 15. 講座のまとめ

この講座では、第1〜10回で Rust の言語と標準ライブラリを、第11〜13回で AI と協働する開発の進め方を学びました。どちらも同じ `logsum` を題材にしてきました。

| 回 | `logsum` に加えたもの | 主な Rust の考え方 |
| --- | --- | --- |
| 3 | 行の分割と借用 | 参照とライフタイム |
| 4 | 記録の型と状態 | 構造体・enum・パターン |
| 5 | 読み込みと失敗 | `Result`・`?`・独自のエラー型 |
| 6 | 出力先の差し替え | trait とジェネリクス |
| 7 | 集計と抽出 | イテレータとクロージャ |
| 8 | module と CLI | 公開範囲・clap |
| 9 | 複数ファイルの並行読み込み | スレッド・scope・rayon |
| 10 | 時間制限つきの読み込み | async・tokio |
| 11 | `--fail-on` の要求と契約 | `ExitCode`・統合テスト |
| 12 | 提案の検証とデバッグ | テストの実行・反例の縮小・`dbg!` |
| 13 | 契約の改訂と JSON の拡張 | `Option` による後方互換 |

Rust の型と所有権は、多くの誤りをコンパイルの時点で見つけます。しかし、第11〜13回で扱った誤り（`==` と `>=` の取り違え、決定の書き換え、出力の前の終了、理由のない複製）は、どれもコンパイラには見つけられません。それを見つけるのは、要求から独立して書いた契約と、差分を読んで理由を問うレビューです。AIがコードを書く速さが上がるほど、この二つの価値は上がります。

今回扱わなかったものもあります。実際の GitHub Actions のワークフローの書き方、ブランチ保護の設定、セマンティックバージョニングによる版の付け方、crates.io への公開は、この講座の範囲外です。Sustain の記録の書き方は、これらの道具を使う場合にもそのまま役立ちます。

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
