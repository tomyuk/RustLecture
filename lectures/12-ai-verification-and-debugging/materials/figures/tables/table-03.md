# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `legacy_arguments` | 旧形式を維持 | 授業内 |
| `explicit_minimum` | オプションの解釈 | 授業内 |
| `reject_unknown_level` | 未知レベルの引数エラー | 授業内 |
| `selection` | 抽出結果 | 授業内 |
| `strict_before_filter` | BROKEN行を見落とさない | 授業内 |
| `empty_input` | 空入力の結果 | 授業内 |
| `preserve_message_rules` | 不正をpanicへ変えない | 事後課題 |
| `no_matching_records` | 対象0件の結果 | 事後課題 |
| `argument_count` | 引数の契約を維持 | 事後課題 |
| `output_failure` | 出力故障を無視しない | 事後課題 |
