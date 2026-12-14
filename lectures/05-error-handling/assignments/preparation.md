# 第5回 事前準備

Author: Tomoyuki Kano

目安20〜30分。前回のコードと設計メモを読み、今回の問い「失敗を、呼び出し側が判断できる情報として渡すにはどうするか。」に関係する受け渡しを一つ挙げる。

Rust edition 2024、rustfmt、Clippyを準備する。外部依存クレートは使用しない。Rustツールチェーン準備後は外部サービスへ接続せず実行できる。

講座ルートでcargo check --locked --manifest-path lectures/05-error-handling/examples/demo/Cargo.tomlを実行する。コンパイルが通ることと、要求どおりの結果が出ることを区別し、[ハンズオン](../materials/hands-on.md)の標準出力も確認する。

予習で新しい構文を暗記する必要はない。前回の設計で保持している値と、変更・失敗の可能性を短くメモする。
