# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `text_summary` | 文字列からの集計 | 授業内 |
| `empty_text` | 空文字列の集計 | 授業内 |
| `parse_failure` | 不正行の位置 | 授業内 |
| `cli_success` | CLIの正常出力と終了0 | 授業内 |
| `cli_bad_input` | 不正入力の終了1とstderr | 授業内 |
| `cli_usage` | 引数不足の終了2 | 授業内 |
| `missing_file` | ファイル不在の終了1 | 事後課題 |
| `too_many_args` | 引数過多の終了2 | 事後課題 |
| `writer_failure` | Writer失敗の伝播 | 事後課題 |
| `empty_file` | 空ファイルの0件出力 | 事後課題 |
