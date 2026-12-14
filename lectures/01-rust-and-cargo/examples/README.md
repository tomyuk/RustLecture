# 第1回 コード例

[ハンズオン](../materials/hands-on.md)に操作手順を記載する。

## 授業で実行するコード

demoは標準ライブラリだけを使う独立したCargoプロジェクト。demo内でcargo run --bin basics、cargo run --bin summary、cargo testを実行する。

## 意図的に失敗する例

diagnostics/immutable.rsはE0384、semicolon.rsとbranch_type.rsはE0308を確認する。通常のCargoビルド対象に含めない。コードをコピーして修正し、元の失敗例は残す。

## 先に作成した本文の例

src/bin/sample_02.rs、sample_03.rsは講義本文の独立したコード例。このディレクトリのCargo.tomlで実行できる。demoとは別packageなので、一度に混ぜてコピーしない。
