# 第5回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `boxed_error` | [src/bin/boxed_error.rs](demo/src/bin/boxed_error.rs) |
| `exit_code` | [src/bin/exit_code.rs](demo/src/bin/exit_code.rs) |
| `option_result` | [src/bin/option_result.rs](demo/src/bin/option_result.rs) |
| `policies` | [src/bin/policies.rs](demo/src/bin/policies.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0277 |
| [missing_from.rs](diagnostics/missing_from.rs) | E0277 |
| [non_exhaustive.rs](diagnostics/non_exhaustive.rs) | E0004 |
| [mismatched_err.rs](diagnostics/mismatched_err.rs) | E0308 |
