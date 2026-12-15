# 演習：JSON に fail_on を加える

| ファイル | 変更 |
| --- | --- |
| `src/output.rs` | `Report` に `fail_on: Option<(Level, usize)>` を足し、`write_json` で `Some` のときだけ末尾に書く |
| `src/app.rs` | `report` で `Report` を作るときに、`args.fail_on` から `(level, count_at_least(..))` を作って渡す |
