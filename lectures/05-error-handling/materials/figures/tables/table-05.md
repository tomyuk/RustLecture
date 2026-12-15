# `Box<dyn Error>` と外部クレート

| 属性 | 生成されるもの | 第6・7節で手で書いたもの |
| --- | --- | --- |
| `#[error("...")]` | `impl Display`。`{line}` や `{0}` でフィールドを埋め込む | `fmt` の中の `write!` |
| `#[derive(Error)]` | `impl std::error::Error` | `impl Error for ... {}` |
| `#[source]` | `source()` がそのフィールドを返す | `fn source(&self)` の `match` |
| `#[from]` | `impl From<ParseError> for LoadError`（`#[source]` も兼ねる） | `impl From` |
| `#[error(transparent)]` | 表示と `source()` を中のエラーへ委ねる | なし |
