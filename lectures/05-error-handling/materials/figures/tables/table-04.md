# `Box<dyn Error>` と外部クレート

| クレート | 使う側 | 役割 | `logsum` での場所 |
| --- | --- | --- | --- |
| `thiserror` | ライブラリ | エラー型の `enum`・構造体に `Display`・`Error`・`From` を derive で付ける | `src/error.rs` |
| `anyhow` | アプリケーション | どんなエラーも `anyhow::Error` にまとめ、`.context(...)` で「何をしようとしていたか」を足す | `src/main.rs` |
