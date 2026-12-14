# 第13回 事前準備

Author: Tomoyuki Kano

目安30〜60分（最終成果物の事前提出を含む）。

1. 第12回の検証報告を読み直し、三つの提案について「何を保ち、何を変えたか」を一行ずつメモする。
2. [最終成果物の発表と相互レビュー](final-presentation.md)の事前提出物を用意し、前日までに提出する。
3. 講座ルートで次を実行し、JSON の末尾と終了コードを確かめる。

```sh
cargo run --locked --manifest-path lectures/13-ai-review-and-mdes-sustain/examples/demo/Cargo.toml -- shared/data/sample.log --format json --fail-on error; echo "status=$?"
```
