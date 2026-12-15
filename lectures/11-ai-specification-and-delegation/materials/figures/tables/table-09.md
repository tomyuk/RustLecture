# 配布コードを読む

| ファイル | 変更 | 対応する決定 |
| --- | --- | --- |
| `cli.rs` | `fail_on: Option<LevelArg>` を追加 | 知らないレベルは clap が2で断る |
| `gate.rs`（新規） | `Verdict`、`count_at_least`、`judge` | 判定を一か所にまとめる |
| `app.rs` | `run` が `anyhow::Result<Verdict>` を返す | 出力の後に判定。読み込みの失敗は `Err` |
| `main.rs` | `anyhow::Result<ExitCode>` を返す | 理由を標準エラーに書き、3で終わる |
| `tests/fixtures/junk.log`（新規） | 本文に ERROR を含む不正な行 | 読み飛ばした行を数えないことの確認 |
