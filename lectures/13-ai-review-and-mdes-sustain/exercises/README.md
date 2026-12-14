# 第13回 授業内演習

要求から実装へ生じた意味差分を監査し、作業PRとRelease PRの条件を分ける。統合の証拠を模擬パケットで確認し、Sustainから次のManifestへつなぐ。

## 実装の契約

### evaluate_work

Issue、専用Branch、develop宛、現在の版に一致する検証、local act、監査、文書、レビューを確認する。未実行を成功へ変換しない。

### evaluate_release

developからmainのRelease PRと、統合済みの成果物、同じ版の統合検証、完全監査、文書、次Manifestを確認する。単なるタグ作成をリリース完了としない。

## 進め方

1. starter/src/lib.rsと配布済みの型を読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. diagnostics/rejected.rsの可否を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
