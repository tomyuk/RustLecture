# 第1回 事前準備

目安は15〜30分。ネットワークやOSの準備状況により長くなることがあるため、授業開始前に完了する。

## 必要なもの

- edition 2024を利用できるRustの安定版ツールチェーン。本教材の検証バージョンは検証記録を参照する。
- エディタ。Rust向け補完・診断を使う場合はrust-analyzerを設定する。
- ターミナルとGit。

導入手順は[Rust公式のインストール案内](https://www.rust-lang.org/tools/install)を参照する。OSごとに必要なリンカー等が異なるため、インストールコマンドの成功だけでなくcargo runまで確認する。

## 動作確認

```sh
rustc --version
cargo --version
rustfmt --version
cargo clippy --version
```

講座ルートから次を実行する。

```sh
cargo check --locked --manifest-path lectures/01-rust-and-cargo/examples/demo/Cargo.toml
cargo run --locked --manifest-path lectures/01-rust-and-cargo/examples/demo/Cargo.toml --bin basics
```

count=3、label=recordsが表示されることを確認する。Clippyやrustfmtがない場合はrustupのcomponent管理で追加する。

## 事前に考えること

空の整数列の件数・合計・最大値を何にするか、PythonかJavaならどう表すかを短くメモする。Rustのコードを書いておく必要はない。
