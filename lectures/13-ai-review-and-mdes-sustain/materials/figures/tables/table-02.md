# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `evaluate_work` | Issue、専用Branch、develop宛、現在の版に一致する検証、local act、監査、文書、レビューを確認する。未実行を成功へ変換しない。 |
| `evaluate_release` | developからmainのRelease PRと、統合済みの成果物、同じ版の統合検証、完全監査、文書、次Manifestを確認する。単なるタグ作成をリリース完了としない。 |
