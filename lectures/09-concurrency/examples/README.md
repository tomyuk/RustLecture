# 第9回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `atomic_rwlock` | [src/bin/atomic_rwlock.rs](demo/src/bin/atomic_rwlock.rs) |
| `rc_vs_arc` | [src/bin/rc_vs_arc.rs](demo/src/bin/rc_vs_arc.rs) |
| `scoped` | [src/bin/scoped.rs](demo/src/bin/scoped.rs) |
| `worker_pool` | [src/bin/worker_pool.rs](demo/src/bin/worker_pool.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0277 |
| [refcell_shared.rs](diagnostics/refcell_shared.rs) | E0277 |
| [spawn_borrow.rs](diagnostics/spawn_borrow.rs) | E0373 |
| [moved_twice.rs](diagnostics/moved_twice.rs) | E0382 |
