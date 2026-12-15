# 第11回 事後課題

Author: Tomoyuki Kano

目安1〜2時間。第11〜13回は同じ `--fail-on` を題材に続く。

## 要件

保留の4件（`skipped_lines_never_count`・`any_file_can_trigger`・`every_load_path_agrees`・`json_output_is_unchanged`）を `cargo test --locked -- --include-ignored` で通す。凍結した `tests/requirements.rs` は書き換えない。あわせて、自分の Manifest・ADR・AIへの依頼文と、採用手順の記録（どの手順で何を見つけたか）を提出する。

```sh
cargo test --locked -- --include-ignored
```

凍結した契約10件と自分の追加テストがすべて成功し、0件失敗であることが完了の目安。tests/requirements.rs を変えていないことは `sha256sum tests/requirements.rs` を contracts/frozen.json と比べて確かめる。

## 追加検証

自分のテストを tests/mine.rs に一つ以上加える。入力・期待値・検出したい誤実装を示す。凍結した契約にない観点（たとえば `--fail-on info` で空ファイルを渡したとき）を選ぶ。

## 提出物

1. Manifest（問題・利用者・価値仮説・受け入れ条件・非目標・撤退条件）。
2. ADR（状況・決定・代替案二つ以上・結果）。
3. AIへの依頼文。AIを使わなかった場合も書く。
4. 採用手順の記録：五つの手順それぞれで確かめたことと、見つけた問題。
5. 確かめていないことの一覧。

## 提出前

```sh
cargo fmt --all -- --check
cargo test --locked -- --include-ignored
cargo clippy --all-targets --locked -- -D warnings
```

評価は動作30点、テスト20点、Manifest と ADR 30点、依頼文と採用記録20点。講座全体の各回課題の内部評価として扱う。
