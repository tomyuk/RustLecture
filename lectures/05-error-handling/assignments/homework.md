# 第5回 事後課題

Author: Tomoyuki Kano

目安1〜2時間。最終課題（第13回発表）の準備は講座全体の別枠も使う。

## 要件

注釈行・既定の方針・From による変換・続ける方針の4件のテストを通す。そのうえで ParseErrorKind に種類を一つ追加し（たとえば、メッセージが長すぎる行を拒否する TooLong）、parse_line・テスト・CLIの表示がどう変わったかを記録する。Policy::Skip で実行したときの表示も確かめる。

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
