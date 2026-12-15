# 配布コードを読む

| ファイル | 役割 | 依存するもの | 加わった回 |
| --- | --- | --- | --- |
| `line.rs` | 一行を借用のまま分ける | なし | 第3回 |
| `model.rs` | `Level`・`Record`・`RunState` | `line` | 第4回 |
| `error.rs` | `ParseError`・`LoadError`（thiserror） | なし | 第5回 |
| `parse.rs` | テキストとファイルを `Parsed` に | `model`、`error` | 第5回 |
| `summary.rs` / `sink.rs` | 件数の集計と出力先の trait | `model`、`parse` | 第6回 |
| `query.rs` | 絞り込み・数え上げ・頻出メッセージ | `model` | 第7回 |
| `cli.rs` | `Args`（clap）、`LevelArg`、`Format` | `model`、`parse` | 第8回 |
| `output.rs` | `Report` をテキストかJSONで書く | `summary` | 第8回 |
| `app.rs` | 読み込みから出力までをつなぐ | 上のすべて | 第8回 |
| `main.rs` | 引数を解析して `app::run` を呼ぶ | `cli`、`app` | 第8回 |
