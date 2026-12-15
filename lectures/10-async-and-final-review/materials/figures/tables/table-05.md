# 配布コードを読む

| プログラム | 対応する節 | 内容 |
| --- | --- | --- |
| [overlap](../../../examples/demo/src/bin/overlap.rs) | 2、5 | 順に待つ場合と重ねる場合の時間、Future の遅延評価 |
| [spawn_send](../../../examples/demo/src/bin/spawn_send.rs) | 6 | `tokio::spawn` と `Arc`、`spawn_local` と `Rc` |
| [cancel](../../../examples/demo/src/bin/cancel.rs) | 7 | タイムアウトで失われる状態と残る作用、`abort` |
| [async_trait](../../../examples/demo/src/bin/async_trait.rs) | 9 | trait の中の `async fn`、async クロージャ |
| [deadline](../../../examples/demo/src/bin/deadline.rs) | 12 | `fetch_until` と `select!`、仮想時刻 |
