# 第5回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-13

## 0. 場所と前提を確認する

最初のcdは講座リポジトリのルートで実行する。以後は第5回のフォルダが基準。

```sh
cd lectures/05-error-handling
pwd
rustc --version
cargo --version
```


## 1. まず結果を予測する

examples/demo/src/main.rsを開き、どの関数へ何を渡すかを図にする。`logsum` に `error` と `parse` module を足す。読めない行の理由を型で返し、不正な行で止めるか記録して続けるかを `Policy` で選べるようにする。ライブラリのエラー型は `thiserror` で定義し、CLIの `main` は `anyhow` で文脈を足す。

標準出力の値だけでなく、失敗した場合の戻り値や終了も予測する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/invalid.log --skip
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
受け付けた行: 1
読み飛ばした行: 2行目: 不明なレベル "DEBUG" です
```

動作例は完成例（`solutions/reference`）の `logsum` を依存に持つ。完成例のテストは `cargo test --locked --manifest-path solutions/reference/Cargo.toml` で実行し、今回の10件と前回までの回帰テストがすべて成功する。


## 2.5 本文の節に対応する実行例

- `boxed_error`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin boxed_error`
- `exit_code`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin exit_code`
- `option_result`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin option_result`
- `policies`：`cargo run --locked --manifest-path examples/demo/Cargo.toml --bin policies`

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
| `missing_from.rs` | E0277 |
| `non_exhaustive.rs` | E0004 |
| `mismatched_err.rs` | E0308 |

修正はコピーで行い、配布用の失敗例は残す。エラーが消えたことだけでなく、元の意図を保っているかを説明する。

## 4. スターターの初期状態を確認する

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

初期状態はcheck成功。`requirements` は0件成功・6件失敗・4件保留。前回までの回帰テストはすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。


## 5. 一つずつ成功させる

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml parse_line_accepts_valid
cargo test --locked --manifest-path exercises/starter/Cargo.toml parse_line_reports_reason_and_line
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

注釈行・既定の方針・From による変換・続ける方針の4件のテストを通す。そのうえで ParseErrorKind に種類を一つ追加し（たとえば、メッセージが長すぎる行を拒否する TooLong）、parse_line・テスト・CLIの表示がどう変わったかを記録する。Policy::Skip で実行したときの表示も確かめる。

保留4件は-- --ignoredで実行できる。完成後はignoreを外し、通常のテストで配布10件と追加テストの成功、0失敗、0ignoredを確認する。詳細は[課題](../assignments/homework.md)。
