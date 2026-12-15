# 原因を直し、回帰テストを別のファイルに置く

| 不具合 | 原因の行 | 直し方 | 見つけたテスト |
| --- | --- | --- | --- |
| WARN を指定すると ERROR を数えない | `record.level == minimum` | `>=` にする | `higher_levels_also_count` |
| 読み飛ばした行を数える | `+ suspicious`（`parsed.rejected.len()`） | 足さない | `skipped_lines_never_count`（事後課題） |
