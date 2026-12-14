# 第6回 動く例と、別に置いた意図的なコンパイル失敗

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

## demo

`cargo run --locked` で既定の入口（src/main.rs）を、`--bin 名前` で本文の節に対応する例を実行する。既定の入口は完成例（`solutions/reference`）の `logsum` を使う。

| プログラム | ソース |
| --- | --- |
| `impl_trait` | [src/bin/impl_trait.rs](demo/src/bin/impl_trait.rs) |
| `newtype` | [src/bin/newtype.rs](demo/src/bin/newtype.rs) |
| `static_dyn` | [src/bin/static_dyn.rs](demo/src/bin/static_dyn.rs) |
| `std_traits` | [src/bin/std_traits.rs](demo/src/bin/std_traits.rs) |

## diagnostics

通常のビルドから分けてある。各ファイルの先頭コメントに期待する診断を書いてある。

| ファイル | 期待する診断 |
| --- | --- |
| [rejected.rs](diagnostics/rejected.rs) | E0191 |
| [generic_method_dyn.rs](diagnostics/generic_method_dyn.rs) | E0038 |
| [orphan.rs](diagnostics/orphan.rs) | E0117 |
| [missing_bound.rs](diagnostics/missing_bound.rs) | E0369 |
| [unsatisfied_bound.rs](diagnostics/unsatisfied_bound.rs) | E0277 |
