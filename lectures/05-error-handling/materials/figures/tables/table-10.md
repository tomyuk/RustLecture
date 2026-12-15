# 受け入れ条件

| テスト | 確かめる振る舞い |
| --- | --- |
| `all_files_succeed` | 二つのファイルの行と合計。標準エラーは空、終了コード0 |
| `missing_file_does_not_stop_others` | 存在しないファイルを挟んでも残りを読む。標準エラーは一行、終了コード1 |
| `bad_line_without_skip_reports_line_number` | `--skip` なしの不正な行は、そのファイルだけ失敗。理由に行番号 |
| `skip_counts_rejected_lines` | `--skip` で不正な行を拒否として数える |
| `usage_errors_exit_2` | 引数なし・知らないオプションで終了コード2、標準出力は空 |
