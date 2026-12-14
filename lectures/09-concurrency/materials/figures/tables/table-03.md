# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `empty_batch` | 入力ファイル0個 | 授業内 |
| `all_records` | 全ファイルの件数 | 授業内 |
| `input_order` | 入力順で結果を統合 | 授業内 |
| `missing_input` | 不在ファイルの位置 | 授業内 |
| `invalid_input` | 不正ファイルの位置 | 授業内 |
| `bounded_workers` | 33ファイルは拒否 | 授業内 |
| `shared_success` | 共有カウンタの件数 | 事後課題 |
| `same_as_channel` | チャネルとの一致 | 事後課題 |
| `shared_failure` | 共有方式の入力失敗 | 事後課題 |
| `shared_empty` | 共有方式の空入力 | 事後課題 |
