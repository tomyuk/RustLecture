# 受け入れ条件

| テスト | 確かめる振る舞い |
| --- | --- |
| `scoped_with_one_job_matches_sequential` | `--mode scoped --jobs 1` が順次版と同じ出力 |
| `rayon_with_two_jobs_matches_sequential` | `--mode rayon --jobs 2` が順次版と同じ出力 |
| `many_files_with_few_jobs` | 50ファイルを3本で読んでも順次版と同じ出力 |
| `zero_jobs_is_usage_error` | `--jobs 1` は受け付け、`--jobs 0` は終了コード2 |
| `failure_is_reported_in_input_order` | 上限があっても、入力順で先の失敗（存在しないファイル）を報告 |
