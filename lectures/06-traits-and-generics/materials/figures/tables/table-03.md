# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `empty_summary` | 空入力の0件表示 | 授業内 |
| `memory_output` | MemorySinkの内容 | 授業内 |
| `repeated_output` | 複数出力の保存 | 授業内 |
| `writer_output` | Writerのバイト列 | 授業内 |
| `error_propagates` | 出力失敗の伝播 | 授業内 |
| `count_warn` | Warnだけの集計 | 授業内 |
| `dynamic_sink` | dynへの借用 | 事後課題 |
| `boxed_sink` | Boxで所有する出力先 | 事後課題 |
| `real_file` | 実ファイルの内容 | 事後課題 |
| `changed_format_sink` | 新しい出力形式の追加 | 事後課題 |
