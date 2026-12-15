# 配布コードを読む：logsum に `query` を足す

| 関数 | 受け取るもの | 流れる要素 | 返すもの | クロージャ |
| --- | --- | --- | --- | --- |
| `at_least` | `&[Record]`、`Level` | `&Record` | `impl Iterator<Item = &Record>`（遅延） | `move` で `Level` を持つ |
| `count_by` | `&'a [Record]`、キー関数 | `&'a Record` | `HashMap<K, usize>` | `F: Fn(&'a Record) -> K` |
| `top_messages` | `&[Record]`、件数 | `&Record` | `Vec<(&str, usize)>` | 並べ替えの比較関数 |
| `redact` | `&mut [Record]`、語 | `&mut Record` | 書き換えた件数 | `FnMut`（外の件数を増やす） |
