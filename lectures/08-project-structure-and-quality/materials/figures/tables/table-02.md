# package・crate・module

| 単位 | 何か | 今回の例 |
| --- | --- | --- |
| package | `Cargo.toml` 一つで管理される単位。crate を一つ以上含む | `logsum`（`solutions/reference`） |
| crate | コンパイルの単位。ライブラリ crate は一つまで、バイナリ crate は複数 | `src/lib.rs`（ライブラリ）、`src/main.rs`（バイナリ） |
| module | crate の中の名前の区切り。木の形に入れ子になる | `line`、`model`、`error`、`parse`、`summary`、`sink`、`query`、`cli`、`output`、`app` |
