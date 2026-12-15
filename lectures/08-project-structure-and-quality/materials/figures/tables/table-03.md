# モジュールの木とファイル

| 宣言を書く場所 | 宣言 | 中身を探すファイル |
| --- | --- | --- |
| `src/lib.rs` | `mod parse;` | `src/parse.rs` |
| `src/lib.rs` | `mod query;` | `src/query.rs`（または `src/query/mod.rs`） |
| `src/query.rs` | `mod rank;` | `src/query/rank.rs` |
