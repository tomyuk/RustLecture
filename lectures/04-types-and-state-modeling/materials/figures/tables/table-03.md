# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `pending_label` | Pendingのラベル | 授業内 |
| `running_label` | Runningのラベル | 授業内 |
| `count_is_not_zero_sentinel` | NoneとSome(0)の区別 | 授業内 |
| `finish_empty` | 空列はDone(0) | 授業内 |
| `finish_records` | 1件の完了 | 授業内 |
| `done_label` | Doneのラベル | 授業内 |
| `failed_label` | Failedのラベル | 事後課題 |
| `failed_has_no_count` | 失敗に完了件数はない | 事後課題 |
| `failed_reason_preserved` | 失敗理由の保持 | 事後課題 |
| `nonzero_count` | 0以外の完了件数 | 事後課題 |
