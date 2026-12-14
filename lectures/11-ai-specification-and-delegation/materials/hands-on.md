# 第11回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-13

## 0. 場所と前提を確認する

最初のcdは講座リポジトリのルートで実行する。以後は第11回のフォルダが基準。

```sh
cd lectures/11-ai-specification-and-delegation
pwd
rustc --version
cargo --version
```


## 1. まず結果を予測する

examples/demo/src/main.rsを開き、どの関数へ何を渡すかを図にする。既存のログ集計CLIへ最小レベル指定を追加する。既定の利用方法、全行の厳密な検証、終了コード、出力形式を保存しながら、要求をAIへ渡せる作業単位にする。

標準出力の値だけでなく、失敗した場合の戻り値や終了も予測する。第11・12回のCLIには入力パスが必要。第13回は模擬ゲートの結果を表示する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- --min-level WARN ../../shared/data/sample.log
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
INFO=0 WARN=1 ERROR=1
```

動作例の通常テストは10件。テストは実AIへの送信なしで再現できる。これらは完成した例の検証で、スターターの初期失敗とは別に数える。

## 3. コンパイル診断を予測してから見る

examples/diagnostics/rejected.rsを開き、可否、問題になりそうな行、その理由を書く。その後、次を実行する。意図的に失敗するコマンドである。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/rejected.rs
```

期待する診断はE0004。修正用のコピーを作り、本文の独立した確認例や完成例と比較して直す。拒否された規則を説明し、単に警告や検査を消す方法で終わらせない。

## 4. スターターの初期状態を確認する

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

初期状態の失敗と、実装後の成功を分けて記録する。第13回のパケットは合成例で、実際の統合は行わない。

## 5. 一つずつ成功させる

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml legacy_arguments
cargo test --locked --manifest-path exercises/starter/Cargo.toml explicit_minimum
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

保留4テストを有効化し、独自の受け入れ例を一つ追加する。Manifest、設計判断、依頼文、対象外の変更、未検証条件を提出する。実AIを使う場合は、利用環境・送信範囲・実行権限を先に定める。API利用や課金は必須にしない。

保留4件は-- --ignoredで実行できる。完成後はignoreを外し、通常のテストで配布10件と追加テストの成功、0失敗、0ignoredを確認する。詳細は[課題](../assignments/homework.md)。
