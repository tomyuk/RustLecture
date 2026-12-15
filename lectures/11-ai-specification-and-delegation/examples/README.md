# 第11回 動作例と診断例

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

この回のフォルダで実行する。CLIには入力ファイルを渡す。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --fail-on error
echo "status=$?"
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin exit_codes
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

一つ目は集計結果を標準出力に書いたあと、標準エラーに `logsum: ERROR 以上の記録が 1 件あります` を書き、終了コード3で終わる。`exit_codes` は四つの終了コード（0・1・2・3）を一覧で示す。diagnostics/ の三つ（rejected.rs：E0004、exit_code_type.rs：E0308、renamed_api.rs：E0425）は意図的なコンパイル失敗で、通常のビルドから分けてある。[ハンズオン](../materials/hands-on.md)に実行手順がある。
