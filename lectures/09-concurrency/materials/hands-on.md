# 第9回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-13

## 0. 場所と前提を確認する

最初のcdは講座リポジトリのルートで実行する。以後は第9回のフォルダが基準。

```sh
cd lectures/09-concurrency
pwd
rustc --version
cargo --version
```


## 1. まず結果を予測する

examples/demo/src/main.rsを開き、どの関数へ何を渡すかを図にする。`logsum` の複数ファイルの読み込みを並行にする。`thread::scope` でファイルごとにスレッドを立てる版と、rayon の `par_iter` で書く版を作り、`--mode` で順次版と切り替えて同じ出力になることを確かめる。

標準出力の値だけでなく、失敗した場合の戻り値や終了も予測する。第8回は入力パスが必須、第9回はファイルの順番が結果に影響する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --mode rayon
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
files=1 INFO=2 WARN=1 ERROR=1 rejected=0
   1 再試行
   1 接続失敗
```

動作例は完成例（`solutions/reference`）の `logsum` を依存に持つ。完成例のテストは `cargo test --locked --manifest-path solutions/reference/Cargo.toml` で実行し、今回の10件と前回までの回帰テストがすべて成功する。


## 2.5 本文の節に対応する実行例

- `atomic_rwlock`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin atomic_rwlock`
- `rc_vs_arc`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin rc_vs_arc`
- `scoped`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin scoped`
- `worker_pool`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin worker_pool`

実行する前に出力を予測し、ソースのコメントと照らし合わせる。

## 3. コンパイル診断を予測してから見る

examples/diagnostics/ には意図的にコンパイルできない例が4つある。各ファイルの先頭コメントに期待する診断が書いてあるので、まず本体だけを読み、拒否される行と理由を予測して書く。その後、次を実行する。意図的に失敗するコマンドである。

```sh
lesson_build_dir=$(mktemp -d)
for file in examples/diagnostics/*.rs; do
  echo "== $file"
  rustc --edition=2024 --out-dir "$lesson_build_dir" "$file" 2>&1 | grep -m1 '^error'
done
```

| ファイル | 期待する診断 |
| --- | --- |
| `rejected.rs` | E0277 |
| `refcell_shared.rs` | E0277 |
| `spawn_borrow.rs` | E0373 |
| `moved_twice.rs` | E0382 |

修正はコピーで行い、配布用の失敗例は残す。エラーが消えたことだけでなく、元の意図を保っているかを説明する。

## 4. スターターの初期状態を確認する

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

初期状態はcheck成功。`requirements` は0件成功・6件失敗・4件保留。前回までの回帰テストはすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。


## 5. 一つずつ成功させる

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml scoped_keeps_input_order
cargo test --locked --manifest-path exercises/starter/Cargo.toml rayon_keeps_input_order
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

残り4件のテストを通す。そのうえで三つ目の方式 `load_channel(paths: &[PathBuf], policy: Policy) -> Result<Vec<Parsed>, LoadError>` を加える。`thread::scope` の中で `mpsc::channel` を使い、各スレッドが `(入力の位置, 結果)` を送り、受信側で入力順に並べ直す。`load_scoped` と同じ入力で同じ結果になるテストと、失敗が入力順で最初のものになるテストを追加し、`drop` で送信側を閉じる位置を説明する。

保留4件は-- --ignoredで実行できる。完成後はignoreを外し、通常のテストで配布10件と追加テストの成功、0失敗、0ignoredを確認する。詳細は[課題](../assignments/homework.md)。
