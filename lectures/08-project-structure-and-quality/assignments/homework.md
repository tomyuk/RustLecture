# 第8回 事後課題

Author: Tomoyuki Kano

目安1〜2時間。最終課題（第13回発表）の準備は講座全体の別枠も使う。

## 要件

残り4件のテストを通す。そのうえで `--format csv` を加える。`level,count` の見出しに続けて `INFO`・`WARN`・`ERROR`・`rejected` の4行を出力する。値の追加を `cli.rs` の `Format` で受け、`output.rs` に `write_csv` を足し、`app::report` で分岐させる。`Vec<u8>` に書かせる単体テストと、バイナリを起動する統合テストを1件ずつ追加する。

starter内でcargo test --locked -- --ignoredを実行すると保留4件だけを動かせる。成功したら4件のignore属性を外し、通常のcargo test --lockedで配布10件と追加テストを実行する。ignore解除後に--ignoredだけを実行して0件になっても完了確認にはならない。

## 追加検証

独自テストを一つ追加する。入力・期待値・検出したい誤実装を示す。実際に測定していない性能や、他環境で未確認の動作を検証済みとしない。

## 提出前

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
```

配布10件＋独自テストが成功し、0件失敗・0件ignoredが完了の目安。第8回のdoc-testは別に1件ある。型・公開範囲・失敗の意味を変えた場合はその理由を記す。

評価は動作35点、テスト25点、設計・説明25点、再現性15点。講座全体の各回課題30%の内部評価として扱い、全体配分は変更しない。
