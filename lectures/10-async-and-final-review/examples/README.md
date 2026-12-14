# 第10回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `async_trait` | [src/bin/async_trait.rs](demo/src/bin/async_trait.rs) |
| `cancel` | [src/bin/cancel.rs](demo/src/bin/cancel.rs) |
| `overlap` | [src/bin/overlap.rs](demo/src/bin/overlap.rs) |
| `spawn_send` | [src/bin/spawn_send.rs](demo/src/bin/spawn_send.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0308 |
| [await_outside_async.rs](diagnostics/await_outside_async.rs) | E0728 |
| [borrowed_future.rs](diagnostics/borrowed_future.rs) | E0373 |
| [recursive_async.rs](diagnostics/recursive_async.rs) | E0733 |
