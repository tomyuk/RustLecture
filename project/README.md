# 共通演習と最終課題の作業起点

Author: Tomoyuki Kano

第3回から第13回まで、講座は一つのログ集計 CLI `logsum` を段階的に育てる。各回のフォルダには、その回だけで検証できる独立したスナップショット（starter・完成例・動作例）がある。

logsum/ は第10回の完成例と同じ内容で、最終課題の作業起点になる。行の分割と借用（第3回）、記録の型（第4回）、読み込みの失敗（第5回）、出力先の trait（第6回）、集計と抽出（第7回）、module と clap（第8回）、複数ファイルの並行読み込み（第9回）、時間制限つきの非同期読み込み（第10回）をすべて含む。

```sh
cargo run --locked --manifest-path project/logsum/Cargo.toml -- shared/data/sample.log
cargo test --locked --manifest-path project/logsum/Cargo.toml -- --include-ignored
```

標準出力の1行目は `files=1 INFO=2 WARN=1 ERROR=1 rejected=0`。終了コードは、正常0、入力・出力の失敗1、使い方の誤り2。失敗は標準エラーへ出す。

## 最終課題の進め方

1. 第10回の総合レビューで、logsum の改善候補を一覧にする。
2. 第11回で候補を一つ選び（講座の題材は `--fail-on`）、Manifest・ADR・凍結した受け入れ契約を書いて、この作業起点に実装する。
3. 第12回で、AIの提案や自分の実装を契約と反例で検証し、回帰テストを置く。
4. 第13回で T-RDE の判定、作業PR、Sustain の記録をまとめ、最終成果物として発表する。

各回の授業内演習は、その回のフォルダの starter で行う。最終成果物は、この作業起点に自分の変更を積み上げたものとして提出する。講座の題材どおり `--fail-on` を実装した完成形は、第13回の完成例（lectures/13-ai-review-and-mdes-sustain/solutions/reference）にある。

[最終課題の評価](../docs/assessment.md) / [第10回の総合レビュー](../lectures/10-async-and-final-review/assignments/final-review.md) / [第13回の発表と相互レビュー](../lectures/13-ai-review-and-mdes-sustain/assignments/final-presentation.md) / [MDES実施手順](../docs/mdes-workflow.md)
