# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `level_from_label_ignores_case` | 大文字小文字を区別しない。不明は `None` | 完全一致で比べる。不明を `Info` にする | 授業内 |
| `level_order_follows_severity` | `Info < Warn < Error` | バリアントの並びを変える | 授業内 |
| `record_owns_message` | 元の行を捨てても使える | `Record` に参照を持たせる | 授業内 |
| `record_rejects_unknown_level` | 不明なレベルは `None` | 既定値で埋める | 授業内 |
| `state_counts_accept_and_reject` | 受理と拒否を別々に数える | 一つの件数にまとめる | 授業内 |
| `read_records_skips_unknown_levels` | 読めない行を数えて続ける | 最初の不明な行で止まる | 授業内 |
| `empty_input_finishes_with_zero` | 何も読まずに終えると0件の完了 | `Pending` のまま返す | 事後課題 |
| `failed_state_does_not_resume` | 失敗後の `accept` は無視 | 失敗から再開する | 事後課題 |
| `finished_state_ignores_later_events` | 完了後の `reject` は無視 | 完了から `Running` に戻る | 事後課題 |
| `labels_round_trip` | `label` と `from_label` が往復する | 片方だけ表記を変える | 事後課題 |
