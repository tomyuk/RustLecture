# 配布コードを読む：logsum に `error` と `parse` を足す

| 名前 | 種類 | 役割 | この回の論点 |
| --- | --- | --- | --- |
| `ParseErrorKind` | `enum` | 読めない理由の種類 | `thiserror` の `#[error]`、データを持つ種類 |
| `ParseError` | 構造体 | 行番号と理由 | 比較できるエラー型。テストで `assert_eq!` できる |
| `LoadError` | `enum` | 読み込みの失敗と解析の失敗 | `#[source]` と `#[from]`、ファイル名を持たせる |
| `Policy` | `enum` | 止めるか続けるか | `#[default]` で既定値を決める |
| `Parsed` | 構造体 | 受け付けた行と、読み飛ばした行の理由 | 続ける方針でも失敗を捨てない |
| `parse_line` | 関数 | 一行を解析 | `ok_or_else` と `?`、理由を区別する |
| `parse_text` | 関数 | 全行を解析 | 方針による分岐を `match` の組で書く |
| `load` | 関数 | ファイルを読んで解析 | `map_err` で文脈を足す。`#[from]` による `?` |
