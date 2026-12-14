# 第3回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-13

## 0. 場所と前提を確認する

最初のcdは講座リポジトリのルートで実行する。以後は第3回のフォルダが基準。

```sh
cd lectures/03-borrowing-and-lifetimes
pwd
rustc --version
cargo --version
```


## 1. まず結果を予測する

examples/demo/src/main.rsを開き、どの関数へ何を渡すかを図にする。ログの一行を所有したまま、区切りの左右を参照として取り出す。加工したいときだけ可変参照を渡す。

標準出力の値だけでなく、失敗した場合の戻り値や終了も予測する。第8回は入力パスが必須、第9回はファイルの順番が結果に影響する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
level=INFO message=起動しました
INFO|起動しました [checked]
```

動作例の通常テストは10件。第8回には公開文書のdoc-testも1件ある。これらは完成した例の検証で、スターターの初期失敗とは別に数える。

## 3. コンパイル診断を予測してから見る

examples/diagnostics/rejected.rsを開き、可否、問題になりそうな行、その理由を書く。その後、次を実行する。意図的に失敗するコマンドである。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

期待する診断はE0502。修正用のコピーを作り、本文の独立した確認例や完成例と比較して直す。拒否された規則を説明し、単に警告や検査を消す方法で終わらせない。

## 4. スターターの初期状態を確認する

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

第8回の引数不正の1件は、配布済みのmainで既に扱っているため初期状態から成功する。他の回に機械的に成功件数を合わせない。

## 5. 一つずつ成功させる

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml ascii
cargo test --locked --manifest-path exercises/starter/Cargo.toml japanese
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

longerを実装し、二つの文字列への参照から、UTF-8バイト数が長い方を返す。同長なら左、両方空なら空。寿命を延ばすのではなく、両入力と戻り値の利用可能な関係を説明する。

保留4件は-- --ignoredで実行できる。完成後はignoreを外し、通常のテストで配布10件と追加テストの成功、0失敗、0ignoredを確認する。詳細は[課題](../assignments/homework.md)。
