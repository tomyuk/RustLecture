# 第12回 動作例と診断例

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

この回のフォルダで実行する。CLIには入力ファイルを渡す。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- --min-level WARN ../../shared/data/sample.log
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

期待出力は`INFO=0 WARN=1 ERROR=1`。diagnostics/rejected.rsは意図的なコンパイル失敗で、通常のビルドから分けてある。[ハンズオン](../materials/hands-on.md)に実行手順がある。

proposals/filter-first、panic-on-invalid、extra-cloneは独立crate。候補ごとのコマンド・期待される失敗・採否の判断は[ハンズオン](../materials/hands-on.md)を参照。
