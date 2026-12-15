# 第3回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `borrow_rules` | [src/bin/borrow_rules.rs](demo/src/bin/borrow_rules.rs) |
| `reborrow` | [src/bin/reborrow.rs](demo/src/bin/reborrow.rs) |
| `record_view` | [src/bin/record_view.rs](demo/src/bin/record_view.rs) |
| `slices` | [src/bin/slices.rs](demo/src/bin/slices.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0502 |
| [push_while_borrowed.rs](diagnostics/push_while_borrowed.rs) | E0502 |
| [two_mutable.rs](diagnostics/two_mutable.rs) | E0499 |
| [move_while_borrowed.rs](diagnostics/move_while_borrowed.rs) | E0505 |
| [return_local.rs](diagnostics/return_local.rs) | E0515 |
| [outlive.rs](diagnostics/outlive.rs) | E0597 |
| [thread_borrow.rs](diagnostics/thread_borrow.rs) | E0373 |
