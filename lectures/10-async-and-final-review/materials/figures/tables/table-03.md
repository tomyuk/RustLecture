# ブロッキング処理を混ぜない

| 処理 | `async fn` の中で | 代わりに |
| --- | --- | --- |
| 一定時間待つ | `std::thread::sleep` は不可 | `tokio::time::sleep(..).await` |
| 重い計算 | そのまま書くとほかのタスクを止める | `tokio::task::spawn_blocking` |
| 同期のファイル読み込み | 短いなら許容、長いなら止める | `tokio::fs`、または `spawn_blocking` |
| `std::sync::Mutex` | `.await` をまたいで持たなければ可 | またぐなら `tokio::sync::Mutex` |
