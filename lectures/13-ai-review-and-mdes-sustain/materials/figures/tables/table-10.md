# 作業PRとリリースPRを分ける

| | 作業PR | リリースPR |
| --- | --- | --- |
| 向き | 作業ブランチ → develop | develop → main |
| 単位 | 一つの Issue（一つの要求） | リリースに含める複数の作業PR |
| 主な問い | この変更は要求を満たし、develop に入れてよいか | develop の今の状態を、利用者に届けてよいか |
| 必要な記録 | 差分、テスト結果、T-RDE、既知の制約、Follow-up | 含める作業PRの一覧、統合後の検証、リリースノート、移行手順、既知の制約 |
| テンプレート | [work-pr.md](../../../../../docs/mdes/templates/work-pr.md) | [release-pr.md](../../../../../docs/mdes/templates/release-pr.md) |
