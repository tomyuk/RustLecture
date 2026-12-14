# 11. テストは何を確かめているか

| テスト名 | 期待する振る舞い | 段階 |
| --- | --- | --- |
| `wait_returns` | 待機後に値を返す | 授業内 |
| `pair_values` | 二つの結果を順序付きで返す | 授業内 |
| `overlap_waits` | 仮想時刻で待機が重なる | 授業内 |
| `times_out` | 期限超過をErrにする | 授業内 |
| `within_limit` | 期限内の値7 | 授業内 |
| `future_is_lazy` | Future作成だけでは実行しない | 授業内 |
| `blocking_values` | 別実行での合計 | 事後課題 |
| `blocking_empty` | 空列の合計0 | 事後課題 |
| `wide_sum` | u32を超える合計をu64で扱う | 事後課題 |
| `cancelled_future_drops_local_state` | timeout時にローカル状態をdrop | 事後課題 |
