# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `valid` | 日本語の正しい行 | 授業内 |
| `delimiter` | 区切りのない行番号 | 授業内 |
| `invalid_level` | 未知のレベルを拒否 | 授業内 |
| `empty_message` | 空メッセージを拒否 | 授業内 |
| `correct_line` | 2行目の不正を報告 | 授業内 |
| `pipe_in_message` | 追加の区切りを保持 | 授業内 |
| `empty_file` | 空ファイルは正常 | 事後課題 |
| `blank_line` | 空行は不正 | 事後課題 |
| `missing_file` | ファイル不在はIo | 事後課題 |
| `crlf_file` | CRLFの読み込み | 事後課題 |
