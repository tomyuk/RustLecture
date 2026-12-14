# 第2回 事前準備

目安20〜30分。第1回の自分のコードを読み、関数へ渡した値、戻ってきた値、mutを付けた変数を一つずつ挙げる。空入力とSome(0)の違いも言葉にする。

Rust edition 2024を使えるツールチェーン、rustfmt、Clippyを準備する。講座ルートで次を実行する。

```sh
rustc --version
cargo --version
cargo run --locked --manifest-path lectures/02-ownership-and-moves/examples/demo/Cargo.toml --bin scope
```

outer: begin、inner: INFO boot、outer: endの順に表示されることを確認する。実行環境が整った後の教材コードには外部クレートや外部サービスへの接続は不要。

予習では、整数を別の変数へ代入した後も元の変数を使える理由を、自分の現在の理解で記す。所有権の用語を覚えてくる必要はない。
