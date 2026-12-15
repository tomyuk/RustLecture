# 第13回 動作例と診断例

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

この回のフォルダで実行する。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --format json --fail-on error
echo "status=$?"
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin json_compat
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

一つ目は JSON の末尾に `"fail_on":{"level":"ERROR","count":1}` が加わり、終了コード3で終わる。`json_compat` は改訂前後の JSON を並べ、改訂後が改訂前を前置きとして含むことを示す。diagnostics/ の三つ（rejected.rs：E0004、missing_field.rs：E0063、optional_field.rs：E0308）は意図的なコンパイル失敗で、通常のビルドから分けてある。[ハンズオン](../materials/hands-on.md)に実行手順がある。
