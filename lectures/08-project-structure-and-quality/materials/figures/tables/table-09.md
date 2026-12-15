# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `text_report` | 件数の行と、頻出メッセージ3件 | 頻出の並び順を件数だけで決める | 授業内 |
| `top_and_min_level` | `--min-level error` でも件数は全件 | 絞り込んだ記録で集計する | 授業内 |
| `json_report` | `--format json` で1行のJSON | 形式の分岐を忘れる | 授業内 |
| `broken_line_stops_with_exit_1` | 終了コード1、標準出力は空、標準エラーに行番号 | 部分的な結果を出力する | 授業内 |
| `skip_continues` | `--skip` で `rejected=1`、`--top 0` で頻出なし | `Policy` を渡し忘れる | 授業内 |
| `usage_error_exit_2` | 引数なしで終了コード2 | `paths` を必須にしない | 授業内 |
| `multiple_files_are_merged` | 二つのファイルを合算し `files=2` | 最初のファイルしか読まない | 事後課題 |
| `missing_file_names_path` | ないファイルで終了コード1、標準エラーにパス | 文脈を付けずに `?` で返す | 事後課題 |
| `unknown_format_is_usage_error` | `--format xml` で終了コード2 | 形式を文字列で受けて後で調べる | 事後課題 |
| `version_flag` | `--version` が `logsum 0.8` で始まる | `#[command(version)]` を外す | 事後課題 |
