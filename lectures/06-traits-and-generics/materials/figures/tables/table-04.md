# 関連型と型引数

| 書き方 | 一つの型に対する実装 | 例 |
| --- | --- | --- |
| 型引数 `trait Tr<T>` | `T` ごとに何通りでも | `String: From<&str>` と `String: From<char>` |
| 関連型 `type X;` | 一通りだけ | `Vec<i32>` の `IntoIterator::Item` は `i32` に決まる |
