# 受け入れ条件

| テスト | 確かめる振る舞い |
| --- | --- |
| `text_is_the_default` | `--format` なしは今と同じ一行（既存の振る舞いを壊していないことの確認） |
| `kv_format` | `--format kv` で四行 |
| `out_writes_the_same_to_file` | 標準出力とファイルに同じ内容。オプションは順不同 |
| `unwritable_out_fails_before_reading` | 作れない出力先は終了コード1、標準出力は空 |
| `usage_errors_exit_2` | 引数なし・知らない形式・値のない `--out` は終了コード2 |
