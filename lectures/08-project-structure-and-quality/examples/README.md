# 第8回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `args` | [src/bin/args.rs](demo/src/bin/args.rs) |
| `features` | [src/bin/features.rs](demo/src/bin/features.rs) |
| `semver` | [src/bin/semver.rs](demo/src/bin/semver.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0603 |
| [unresolved_import.rs](diagnostics/unresolved_import.rs) | E0432 |
| [private_field.rs](diagnostics/private_field.rs) | E0616 |
| [missing_path.rs](diagnostics/missing_path.rs) | E0425 |
