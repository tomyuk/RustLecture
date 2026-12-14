# 第2回 コード例

## 動く例

examples/demoは独立したCargoプロジェクト。第2回のフォルダで実行する。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin scope
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin moves
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin function_flow
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin copy_clone
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

scopeはブロックの境界、movesは代入による移動、function_flowは関数への移動と返却、copy_cloneは整数のコピーと原文を残す複製を示す。ライブラリの4テストも収録する。

## 意図的に失敗する例

- diagnostics/assignment_move.rs：代入で移した後の元の名前の使用。
- diagnostics/argument_move.rs：所有権を取る関数へ渡した後の使用。
- diagnostics/inner_scope_move.rs：内側へ移して破棄した後の元の名前の使用。

3例はいずれもE0382を観察する。通常のCargoビルドへは含めない。修正はコピーで行い、原本は変更しない。手順は[ハンズオン](../materials/hands-on.md)を参照する。
