# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `legacy_arguments` | 旧形式PATHの互換性 | 授業内 |
| `explicit_minimum` | WARNの明示指定 | 授業内 |
| `reject_unknown_level` | 未知のレベルを拒否 | 授業内 |
| `selection` | WARN以上の集計 | 授業内 |
| `strict_before_filter` | 除外対象を含む全行検証 | 授業内 |
| `empty_input` | 空入力の0件 | 授業内 |
| `preserve_message_rules` | 空メッセージと未知レベルを拒否 | 事後課題 |
| `no_matching_records` | 対象0件の集計 | 事後課題 |
| `argument_count` | 引数不足・予約オプションを拒否 | 事後課題 |
| `output_failure` | 出力故障のResult | 事後課題 |
