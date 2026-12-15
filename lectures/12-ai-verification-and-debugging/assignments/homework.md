# 第12回 事後課題

Author: Tomoyuki Kano

目安1〜2時間。第13回のレビューと発表の材料になる。

## 要件

`cargo test --locked -- --include-ignored` で、凍結した契約10件・回帰テスト・単体テストをすべて通す。あわせて、三つの提案（exit-early・count-rejected・extra-clone）それぞれについて、再現の手順・観察した結果・採否と理由・確かめていないことをまとめた検証報告を書く。凍結した `tests/requirements.rs` は書き換えない。

```sh
cargo test --locked -- --include-ignored
```

## 検証報告の項目

提案ごとに次を書く。

1. 再現の手順：当てた starter の版、`patch` のコマンド、実行したテストのコマンド。
2. 観察した結果：成功・失敗の件数、失敗したテスト名、失敗の出力の要点。
3. 採否と理由：不採用・修正を求めて再提出・採用のどれか。ADR や Manifest のどこに照らしたか。
4. 確かめていないこと。

自分の `gate.rs` の修正についても、版・環境・コマンド・件数・確かめていないことを書く。

## 追加検証

自分で縮めた反例を一つ以上、tests/regressions.rs に加える。元の入力・縮めた入力・見つけたい誤りを書く。

## 提出前

```sh
cargo fmt --all -- --check
cargo test --locked -- --include-ignored
cargo clippy --all-targets --locked -- -D warnings
```

評価は動作25点、回帰テスト20点、提案の検証報告35点、報告の範囲の正確さ20点。講座全体の各回課題の内部評価として扱う。
