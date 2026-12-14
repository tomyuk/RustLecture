# 第12回 スライド原稿

Author: Tomoyuki Kano

18枚のMarkdown原稿。PPTX/PDFへの変換は未実施。

## 1. 今日の問い

生成物の説明に頼らず、何を根拠に正しさを判断するか。

第11回で凍結した `--fail-on` の契約を変えずに、AIの提案3件と、不具合を含む実装を検証する。


---

## 2. 説明・推測・観察・証拠

説明（AIの文）は根拠にならない。推測は調べる方向を決める。観察に版・環境・コマンド・結果を付けると証拠になる。


---

## 3. 実装と期待値を、同じ誤りから作らない

![実装と期待値を、同じ誤りから作らない](figures/independent-verification.png)


---

## 4. 受け取った三つの提案

exit-early：基準を超えたらその場で終了。count-rejected：読み飛ばした行も数える。extra-clone：複製してから数える。どれも `count_at_least` は `>=` で正しい。


---

## 5. 差分を当てる

starter の複製に `patch -p1`。`--dry-run` で先に試す。提案ごとに別の複製と別の `target`。共有すると、別の提案のビルド結果でテストが動く。


---

## 6. 契約を全件実行する

`cargo test --test requirements -- --include-ignored`。exit-early 7成功・3失敗、count-rejected 9成功・1失敗、extra-clone 10成功。`--include-ignored` なしでは count-rejected も通って見える。


---

## 7. exit-early：出力の前に終了

`process::exit(3)` が `report` より先。標準出力は空。`process::exit` はデストラクタを実行しない。終了コードは `main` の戻り値で表す。Java の `System.exit` も finally を飛ばす。


---

## 8. count-rejected：決定の書き換え

ADR-0001 は読み飛ばした行を数えないと決めた。「安全側」は誰にとっての安全か。考え方を採るなら新しい Manifest。


---

## 9. extra-clone：テストも Lint も通る

`&[Record]` は書き換えられないので、`to_vec` は何も守っていない。既定の Clippy は指摘しない。行を消して再提出（Request Changes）。


---

## 10. 候補の問題を、同じ採点へ潰さない

![候補の問題を、同じ採点へ潰さない](figures/review-three-proposals.png)


---

## 11. 同じ誤解から作られたテスト

starter の `count_at_least` は `==`。付いてきたテストも「WARN で1件」を期待するので成功する。契約の `higher_levels_also_count` は件数（5）で見つける。


---

## 12. 失敗の出力を読む

テスト名 → `panicked at` の行 → `left`・`right` かメッセージ。`--exact` で一件に絞る。`RUST_BACKTRACE=1` はテスト側の呼び出しを示す。


---

## 13. 反例を小さくする

一要素ずつ取り除き、失敗が続けば取り除いたまま、消えたら戻す。minimize：6行 → 1行（壊れた行だけ）。縮めた反例は AI への文脈にも使える。


---

## 14. dbg! で途中を観察する

値をそのまま返すので式の途中に書ける。ファイル・行・式を標準エラーへ。移動させたくなければ `dbg!(&x)`。終わったら消す。


---

## 15. 回帰テストは別のファイルに

最小の反例を `tests/regressions.rs` へ。契約は sha256 で凍結済み。契約は外から、回帰テストは内部の関数を確かめる。


---

## 16. 実行した範囲だけを報告する

![検証したという言葉を、再現できる証拠へ](figures/evidence-chain.png)

版・環境・コマンド・件数・確かめていないこと。この講座の CI は develop と main への PR でだけ動く。


---

## 17. 演習と事後課題

初期状態は5件成功・1件失敗・4件保留（`--include-ignored` で2件失敗）。`gate.rs` を一つずつ直し、回帰テストを置く。診断は E0599。事後課題は提案3件の検証報告。


---

## 18. 振り返りと次回

何を観察し、何を証拠にし、何をまだ確かめていないか。次回は三つの提案の判定を T-RDE の六つの観点で書き直し、契約を ADR に基づいて改訂し、最終成果物を発表する。
