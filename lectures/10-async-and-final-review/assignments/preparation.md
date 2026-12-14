# 第10回 事前準備

Author: Tomoyuki Kano

目安20〜30分。前回のコードと設計メモを読み、今回の問い「待ち時間のある処理をどう構成し、完成した設計をどう評価するか。」に関係する受け渡しを一つ挙げる。

Rust edition 2024、rustfmt、Clippyを準備する。最初にcargo fetch --lockedで依存を取得する。Tokioの取得は初回にネット接続が必要な場合がある。実行自体は外部サービスへ接続しない。

講座ルートでcargo check --locked --manifest-path lectures/10-async-and-final-review/examples/demo/Cargo.tomlを実行する。コンパイルが通ることと、要求どおりの結果が出ることを区別し、[ハンズオン](../materials/hands-on.md)の標準出力も確認する。

予習で新しい構文を暗記する必要はない。前回の設計で保持している値と、変更・失敗の可能性を短くメモする。
