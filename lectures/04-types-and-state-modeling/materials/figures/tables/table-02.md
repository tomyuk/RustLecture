# `derive`：よく使う trait を自動で実装する

| derive | 使えるようになるもの | 条件 |
| --- | --- | --- |
| `Debug` | `{:?}` と `{:#?}` での表示、`assert_eq!` の失敗表示 | フィールドがすべて `Debug` |
| `Clone` | `.clone()` で明示的に複製 | フィールドがすべて `Clone` |
| `Copy` | 代入や引数渡しで、移動ではなく複製 | フィールドがすべて `Copy`（`String` や `Vec` があると不可） |
| `PartialEq` / `Eq` | `==` と `!=` | フィールドがすべて比較可能 |
| `Hash` | `HashMap` のキー、`HashSet` の要素 | `Eq` と一緒に使う |
| `PartialOrd` / `Ord` | `<`、`sort()`、`BTreeMap` のキー | 宣言順・フィールド順で比べる |
| `Default` | `Type::default()` | フィールドがすべて `Default` |
