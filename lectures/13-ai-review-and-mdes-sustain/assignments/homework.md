# 第13回 事後課題

Author: Tomoyuki Kano

目安2〜3時間。最終成果物の仕上げを含む。

## 要件

保留の4件を `cargo test --locked -- --include-ignored` で通す。あわせて、最終成果物の作業PRの説明（テンプレートに沿う）と Sustain の記録（リリースノート・運用手順・既知の制約・受け入れ条件つきの Follow-up・次の Manifest）を提出する。凍結した `tests/requirements.rs` は書き換えない。

```sh
cargo test --locked -- --include-ignored
```

## 作業PRの説明

[work-pr.md](../../../docs/mdes/templates/work-pr.md) に沿って書く。変更の要約、テスト結果（版つき）、T-RDE の六つの観点と判定、既知の制約、Follow-up。GitHub に実際に PR を開くことは必須ではない。開いた場合は、CI がどのイベントで動いたかも書く。

## Sustain の記録

[sustain.md](../../../docs/mdes/templates/sustain.md) に沿って書く。

1. リリースノート：利用者から見た変更。互換性への影響を含める。
2. 運用手順：終了コードの一覧と、CI での使い方。
3. 既知の制約：確かめていない環境と経路。
4. Follow-up：受け入れ条件、担当、時期。
5. 次の Manifest：問題、価値仮説、非目標。

## 提出前

```sh
cargo fmt --all -- --check
cargo test --locked -- --include-ignored
cargo clippy --all-targets --locked -- -D warnings
```

評価は動作20点、T-RDE と判定25点、作業PRの説明20点、Sustain の記録35点。講座全体の各回課題の内部評価として扱う。最終成果物の評価は[講座の評価](../../../docs/assessment.md)を参照する。
