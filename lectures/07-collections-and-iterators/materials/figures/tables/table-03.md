# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `threshold` | 閾値以上を抽出して元も残す | 授業内 |
| `empty_select` | 空入力の抽出 | 授業内 |
| `include_equal` | 閾値と同じ値も含める | 授業内 |
| `loop_counts` | ループのキー別件数 | 授業内 |
| `equivalent` | fold版との結果一致 | 授業内 |
| `repeated_level` | 同じレベルを加算 | 授業内 |
| `redact_errors` | Errorの内容だけ変更 | 事後課題 |
| `owned_messages` | 所有するStringを順に取り出す | 事後課題 |
| `empty_counts` | 空の集計結果 | 事後課題 |
| `empty_transform` | 空の更新と消費 | 事後課題 |
