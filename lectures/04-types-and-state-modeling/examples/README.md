# 第4回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `derives` | [src/bin/derives.rs](demo/src/bin/derives.rs) |
| `patterns` | [src/bin/patterns.rs](demo/src/bin/patterns.rs) |
| `smart_constructor` | [src/bin/smart_constructor.rs](demo/src/bin/smart_constructor.rs) |
| `typestate` | [src/bin/typestate.rs](demo/src/bin/typestate.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0004 |
| [private_field.rs](diagnostics/private_field.rs) | E0603 |
| [move_from_borrow.rs](diagnostics/move_from_borrow.rs) | E0507 |
| [typestate.rs](diagnostics/typestate.rs) | E0599 |
