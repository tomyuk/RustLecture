# 第12回 動作例と診断例

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

この回のフォルダで実行する。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --fail-on warn --top 0
echo "status=$?"
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin minimize
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

一つ目は WARN 以上が2件あるので、集計結果を書いたあと終了コード3で終わる。`minimize` は、読み飛ばした行を数える不具合を再現する6行の入力を、1行まで縮める。

proposals/ の三つの差分は、第11回の starter に `patch -p1` で当てる。diagnostics/ の三つ（rejected.rs：E0599、moved_by_dbg.rs：E0382、missing_partial_ord.rs：E0369）は意図的なコンパイル失敗で、通常のビルドから分けてある。[ハンズオン](../materials/hands-on.md)に実行手順がある。
