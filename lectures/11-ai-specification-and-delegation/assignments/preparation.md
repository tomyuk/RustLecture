# 第11回 事前準備

Author: Tomoyuki Kano

目安20〜30分。第10回の総合レビューで作った改善候補の一覧を読み、今回の問い「AIへ何を委ね、何を仕様と検証の基準として人の手に残すか」に関係する候補を一つ選ぶ。

`logsum` の終了コード（0・1・2）がそれぞれどんなときに返るかを、第5回から第10回の教材かテストで確かめ、短くメモする。

Rust edition 2024、rustfmt、Clippy を準備する。依存クレート（anyhow・thiserror・clap・rayon・tokio）は Cargo.lock で固定している。初回のビルドでは crates.io からの取得が必要になる。

講座ルートで次を実行し、終了コードが3になることを確かめる。

```sh
cargo run --locked --manifest-path lectures/11-ai-specification-and-delegation/examples/demo/Cargo.toml -- shared/data/sample.log --fail-on error; echo "status=$?"
```

生成AIを使う場合は、送信してよい範囲（コードの一部か全体か、ログの実データを含めるか）を先に決めておく。AIの利用や課金は必須ではない。
