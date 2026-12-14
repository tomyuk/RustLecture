# 第2回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-13

## 0. 実行場所を確認する

以下の最初のcdだけは講座リポジトリのルートで実行する。以後は第2回のフォルダを基準とする。

```sh
cd lectures/02-ownership-and-moves
pwd
rustc --version
cargo --version
```

## 1. スコープの境界を観察する（15〜25分）

先にexamples/demo/src/bin/scope.rsを読み、3行の表示順を予測する。

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin scope
```

期待する標準出力は次のとおり。Cargoのビルド表示は含めない。

```text
outer: begin
inner: INFO boot
outer: end
```

recordが使えるブロックを囲む。この出力は破棄の内部処理を直接記録するものではない。所有権を移していないため、通常は内側のブロック終了時にStringが破棄されるとコードから説明する。

## 2. ムーブ前後の名前を確認する（25〜40分）

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin moves
```

```text
before: INFO boot
after: INFO boot [checked]
```

let mut destination = sourceの前後で、sourceとdestinationのどちらが使えるかを書く。sourceが不変でも、移動先を可変にして加工できることを確認する。

## 3. 関数へ渡し、戻り値を受け取る（40〜55分）

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin function_flow
```

```text
marked=記録 [checked]
original_bytes=6
```

rawからライブラリの引数へ、mark_recordへ、戻り値からmarkedへという順に所有者を追う。加工後ではなく加工前にlenを呼んでいる理由を説明する。

## 4. CopyとCloneを比較する（55〜65分）

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin copy_clone
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

```text
count=3 copied=4
original=INFO
marked=INFO [checked]
```

整数では元の値が使え、Stringではcloneを明示して原文を残す。動作例のライブラリテストは4件成功する。ここまでの表示だけから、任意の型のcloneが深い複製だとは一般化しない。

## 5. 診断を予測して確認する（65〜80分）

各ファイルを開き、予測欄に「可／不可」「移動した行」「その後に使おうとした行」を書いてから実行する。次の3コマンドは意図的に失敗する。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/assignment_move.rs
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/argument_move.rs
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/inner_scope_move.rs
```

いずれもE0382を確認する。修正はコピーで行う。少なくとも1例について、複製を増やす以外の方法も検討し、採用した修正と理由を残す。

## 6. 授業内の6テストを成功させる（80〜105分）

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

最初はcheck成功、6件失敗・4件ignoredとなる。Aのmark_recordから実装する。

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml marker_for_ascii
cargo test --locked --manifest-path exercises/starter/Cargo.toml marker_for_empty
cargo test --locked --manifest-path exercises/starter/Cargo.toml marker_preserves_japanese
```

次にBのmark_and_measureを実装し、全体を実行する。

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml
cargo fmt --manifest-path exercises/starter/Cargo.toml --all -- --check
cargo clippy --manifest-path exercises/starter/Cargo.toml --all-targets --locked -- -D warnings
```

授業内6件成功・事後課題4件保留が授業内の目安。fmtで差が出た場合は末尾の-- --checkを外して整形する。テストの期待値を書き換えて通す方法は取らない。

## 7. 振り返り（105〜120分）

所有権図と診断予測を見直し、元の予測が違った箇所を一つ説明する。独自テストの追加は、授業内に時間があれば行い、残った場合は事後課題で完了する。事後課題のignore解除は[課題詳細](../assignments/homework.md)を参照する。
