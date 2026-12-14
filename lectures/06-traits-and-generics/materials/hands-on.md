# 第6回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-13

## 0. 場所と前提を確認する

最初のcdは講座リポジトリのルートで実行する。以後は第6回のフォルダが基準。

```sh
cd lectures/06-traits-and-generics
pwd
rustc --version
cargo --version
```


## 1. まず結果を予測する

examples/demo/src/main.rsを開き、どの関数へ何を渡すかを図にする。ログの集計結果を、メモリ、バイト列、ファイルへ出力する。集計を変えずに出力先を差し替える。

標準出力の値だけでなく、失敗した場合の戻り値や終了も予測する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
INFO=0 WARN=1 ERROR=0
```

動作例の通常テストは10件。これらは完成した例の検証で、スターターの初期失敗とは別に数える。


## 2.5 本文の節に対応する実行例

- `impl_trait`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin impl_trait`
- `newtype`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin newtype`
- `static_dyn`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin static_dyn`
- `std_traits`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin std_traits`

実行する前に出力を予測し、ソースのコメントと照らし合わせる。

## 3. コンパイル診断を予測してから見る

examples/diagnostics/ には意図的にコンパイルできない例が5つある。各ファイルの先頭コメントに期待する診断が書いてあるので、まず本体だけを読み、拒否される行と理由を予測して書く。その後、次を実行する。意図的に失敗するコマンドである。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  echo "== $file"
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

| ファイル | 期待する診断 |
| --- | --- |
| `rejected.rs` | E0191 |
| `generic_method_dyn.rs` | E0038 |
| `orphan.rs` | E0117 |
| `missing_bound.rs` | E0369 |
| `unsatisfied_bound.rs` | E0277 |

修正はコピーで行い、配布用の失敗例は残す。エラーが消えたことだけでなく、元の意図を保っているかを説明する。

## 4. スターターの初期状態を確認する

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。


## 5. 一つずつ成功させる

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml empty_summary
cargo test --locked --manifest-path exercises/starter/Cargo.toml memory_output
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

[実装の契約](../exercises/README.md)に従って授業内の対象を実装する。フィルタを使った実行では、期待するテスト名と件数を確認する。独自のケースを加え、どの誤実装を見付けるかを書く。

## 6. 整形と静的検査

```sh
cargo fmt --manifest-path exercises/starter/Cargo.toml --all -- --check
cargo clippy --manifest-path exercises/starter/Cargo.toml --all-targets --locked -- -D warnings
```

整形差があれば、最後の-- --checkを外して整える。未実装のために付けた限定的なallow属性が不要になったら外す。テスト成功だけでなく、値・失敗・実行順の図がコードと一致するかも確認する。

## 7. 事後課題へ

publish_dynを実装し、関連型を指定したtrait objectを使う。さらに件数だけ保存する出力先を追加する。出力先追加のために集計関数を修正しなかったことを差分で説明する。

保留4件は-- --ignoredで実行できる。完成後はignoreを外し、通常のテストで配布10件と追加テストの成功、0失敗、0ignoredを確認する。詳細は[課題](../assignments/homework.md)。
