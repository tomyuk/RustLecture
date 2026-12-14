# 第8回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-13

## 0. 場所と前提を確認する

最初のcdは講座リポジトリのルートで実行する。以後は第8回のフォルダが基準。

```sh
cd lectures/08-project-structure-and-quality
pwd
rustc --version
cargo --version
```


## 1. まず結果を予測する

examples/demo/src/main.rsを開き、どの関数へ何を渡すかを図にする。ログの解析・集計・入出力をモジュールへ分け、コマンドの入口から成功と失敗を確認する。

標準出力の値だけでなく、失敗した場合の戻り値や終了も予測する。第8回は入力パスが必須、第9回はファイルの順番が結果に影響する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
INFO=2 WARN=1 ERROR=1
```

動作例の通常テストは10件。第8回には公開文書のdoc-testも1件ある。これらは完成した例の検証で、スターターの初期失敗とは別に数える。


## 2.5 本文の節に対応する実行例

- `args`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin args`
- `features`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin features`
- `semver`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin semver`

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
| `rejected.rs` | E0603 |
| `unresolved_import.rs` | E0432 |
| `private_field.rs` | E0616 |
| `missing_path.rs` | E0425 |

修正はコピーで行い、配布用の失敗例は残す。エラーが消えたことだけでなく、元の意図を保っているかを説明する。

## 4. スターターの初期状態を確認する

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

初期状態はcheck成功、testは1件成功・5件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

第8回の引数不正の1件は、配布済みのmainで既に扱っているため初期状態から成功する。他の回に機械的に成功件数を合わせない。

## 5. 一つずつ成功させる

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml text_summary
cargo test --locked --manifest-path exercises/starter/Cargo.toml empty_text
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

missing_file、too_many_args、writer_failure、empty_fileを有効化し、READMEに実行方法、入力形式、終了コード、既知の制約を書く。最終課題の受け入れ条件に照らして不足を一つ補う。

保留4件は-- --ignoredで実行できる。完成後はignoreを外し、通常のテストで配布10件と追加テストの成功、0失敗、0ignoredを確認する。詳細は[課題](../assignments/homework.md)。
