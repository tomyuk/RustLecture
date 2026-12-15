# 第12回 事前準備

Author: Tomoyuki Kano

目安20〜30分。第11回の Manifest・ADR-0001・凍結した契約（tests/requirements.rs）を読み直し、各テストがどの決定を守っているかを短くメモする。

examples/proposals/ の三つの差分を読み、どのテストが落ちそうかを予測しておく。予測は授業の最初に結果と照らす。

講座ルートで次を実行し、終了コードが3になることを確かめる。

```sh
cargo run --locked --manifest-path lectures/12-ai-verification-and-debugging/examples/demo/Cargo.toml -- shared/data/sample.log --fail-on warn --top 0; echo "status=$?"
```

`patch` コマンドが使えることも確かめる（`patch --version`）。
