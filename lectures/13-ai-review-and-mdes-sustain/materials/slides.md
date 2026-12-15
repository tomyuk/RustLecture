# 第13回 スライド原稿

Author: Tomoyuki Kano

18枚のMarkdown原稿。PPTX/PDFへの変換は未実施。

## 1. 今日の問い

AIが関わった変更を、何を根拠に統合し、何を次の開発へ残すか。

テストが通ること、統合してよいこと、利用者に届けてよいことは、それぞれ別の判断。


---

## 2. MDES：Sustainから次のManifestへ

![MDES：Sustainから次のManifestへ戻る](figures/mdes-cycle.png)


---

## 3. コードレビューと T-RDE

コードレビューは差分そのもの。T-RDE は差分と Manifest・ADR・契約の対応。何を保ち、何を変えたか。同じ PR で両方行ってよい。


---

## 4. T-RDE の六つの観点

保存・変換・補完・未解決・逸脱リスク・次回更新。見落とされやすいのは逸脱リスク（テストに合わせた要求の変更）と未解決（空欄は範囲の見積もり過ぎ）。


---

## 5. 四つの判定

Accept・Accept with Follow-up・Request Changes・Reject。Follow-up に回してよいのは、要求を満たしたうえで残る独立した問題だけ。受け入れ条件を書く。


---

## 6. 第12回の提案を判定する

exit-early：Reject。count-rejected：Reject。extra-clone：Request Changes（`to_vec` を消せば Accept）。テストの結果は材料の一つで、判定そのものではない。


---

## 7. 元の仕様より強い主張

「すべての経路で動作」「互換性に影響なし」「CI が通った」「性能に影響なし」。どの観察から言えるかを問い、確かめた範囲で書き直す。


---

## 8. 新しい要求と三つの選択肢

「JSON に件数を入れたい」。断る／テストを消して実装する／要求に基づいて契約を改訂し記録する。二つ目と三つ目を分けるのは記録。


---

## 9. ADR-0002 と frozen.json

`--fail-on` 指定時だけ JSON 末尾に `fail_on`。`null` は却下。frozen.json に sha256・revision・previous_sha256・revision_reason・changed_tests。


---

## 10. 出力を広げる互換性

項目を足す変更の互換性は読み手で決まる。Python の辞書・Ruby の Hash は影響なし。項目の集合を確かめる読み手や Jackson の既定は失敗する。


---

## 11. 演習：JSON に fail_on

`Report` に `Option<(Level, usize)>`。`None` なら何も書かない。件数は `count_at_least` で数え、判定と食い違わない。初期状態は5件成功・1件失敗・4件保留。


---

## 12. 現在の変更に、現在の証拠

![現在の変更に、現在の証拠があるか](figures/current-evidence.png)


---

## 13. 作業PRとリリースPR

![作業の統合とリリースを分ける](figures/work-release.png)

作業PR：一つの変更を develop へ。リリースPR：合わさった状態を main へ。この講座の CI は develop と main への PR で動く。


---

## 14. Sustain の記録

リリースノート、運用手順（終了コードの一覧）、既知の制約、受け入れ条件つきの Follow-up、次の Manifest。


---

## 15. 診断演習

E0004：`Check::Passed` しか扱わない `match`。未実行を合格と報告しないことを、型の網羅性で強制する。

E0063：構造体に足したフィールドを、既存の生成箇所が書いていない。波及先の一覧になる。

E0308：`Option` の項目をタプルとして分解した。`if let Some(..)` で「ないとき」を扱う。


---

## 16. 最終成果物の発表

要求・設計・検証・残したもの。聞き手は T-RDE の観点を一つ担当し、要求と観察を照らして質問する。


---

## 17. 事後課題

保留4件を `--include-ignored` で通す。作業PRの説明と Sustain の記録を提出する。


---

## 18. 講座の振り返り

第1〜10回で Rust を、第11〜13回で AI 協働の進め方を、同じ `logsum` で学んだ。コンパイラが見つけない誤りを見つけるのは、独立した契約と、理由を問うレビュー。
