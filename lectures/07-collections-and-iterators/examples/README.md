# 第7回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `closures` | [src/bin/closures.rs](demo/src/bin/closures.rs) |
| `custom_iter` | [src/bin/custom_iter.rs](demo/src/bin/custom_iter.rs) |
| `lazy` | [src/bin/lazy.rs](demo/src/bin/lazy.rs) |
| `maps` | [src/bin/maps.rs](demo/src/bin/maps.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0382 |
| [fn_mut_as_fn.rs](diagnostics/fn_mut_as_fn.rs) | E0594 |
| [fn_once_as_fn_mut.rs](diagnostics/fn_once_as_fn_mut.rs) | E0525 |
| [collect_unknown.rs](diagnostics/collect_unknown.rs) | E0283 |
