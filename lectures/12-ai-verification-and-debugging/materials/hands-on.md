# 第12回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-14

## 0. 場所と前提を確認する

```sh
cd lectures/12-ai-verification-and-debugging
pwd
rustc --version
cargo --version
```

## 1. まず結果を予測する

examples/proposals/ の三つの差分を読み、凍結した契約のどのテストが落ちるかを予測する。第11回で凍結した `--fail-on` の契約を変えずに、AIから受け取った三つの提案（差分）と、不具合を含む `gate.rs` を検証する。契約を `--include-ignored` まで含めて実行し、失敗を読み、反例を小さくして原因を直し、回帰テストを別のファイルに置く。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --fail-on warn --top 0
echo "status=$?"
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin minimize
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
files=1 INFO=2 WARN=1 ERROR=1 rejected=0
```

`status=3` になる。`minimize` は `6 行 -> 1 行: ["この行は壊れている"]` を出力する。

## 3. 提案を当てて契約を実行する

```sh
lesson=$PWD
for name in exit-early count-rejected extra-clone; do
  rm -rf "/tmp/$name"
  cp -r ../11-ai-specification-and-delegation/exercises/starter "/tmp/$name"
  rm -rf "/tmp/$name/target"
  (cd "/tmp/$name" && patch -p1 -i "$lesson/examples/proposals/$name.diff" && cargo test --locked --test requirements -- --include-ignored)
done
```

予測と結果を照らし、提案ごとに採否と理由を一文で書く。

## 4. コンパイル診断を予測してから見る

examples/diagnostics/rejected.rs を開き、可否と理由を書いてから実行する。意図的に失敗するコマンドである。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

期待する診断は E0599。修正用のコピーで `?` か `match` を使って直す。

## 5. スターターの失敗を読む

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements -- --include-ignored
```

初期状態は5件成功・1件失敗・4件保留。`--include-ignored` では2件が失敗する。単体テストはすべて成功する。

## 6. 一つずつ直す

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements -- --exact higher_levels_also_count
RUST_BACKTRACE=1 cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements skipped -- --include-ignored
cargo test --locked --manifest-path exercises/starter/Cargo.toml -- --include-ignored
```

[実装の契約](../exercises/README.md)に従って `src/gate.rs` を直し、最小の反例を tests/regressions.rs に置く。tests/requirements.rs は書き換えない。

## 7. 整形と静的検査

```sh
cargo fmt --manifest-path exercises/starter/Cargo.toml --all -- --check
cargo clippy --manifest-path exercises/starter/Cargo.toml --all-targets --locked -- -D warnings
```

## 8. 事後課題へ

`cargo test --locked -- --include-ignored` で、凍結した契約10件・回帰テスト・単体テストをすべて通す。あわせて、三つの提案（exit-early・count-rejected・extra-clone）それぞれについて、再現の手順・観察した結果・採否と理由・確かめていないことをまとめた検証報告を書く。凍結した `tests/requirements.rs` は書き換えない。

詳細は[課題](../assignments/homework.md)。
