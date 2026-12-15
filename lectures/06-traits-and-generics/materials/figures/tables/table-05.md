# 標準 trait の地図

| trait | 実装すると使えるもの | derive | Python / Java で近いもの |
| --- | --- | --- | --- |
| `Debug` | `{:?}`、`assert_eq!` の失敗表示 | できる | `__repr__` / `toString()` |
| `Display` | `{}`、`to_string()` | できない | `__str__` / `toString()` |
| `Clone` | `.clone()` | できる | `copy.copy` / `clone()` |
| `Copy` | 代入で移動ではなく複製 | できる（`Clone` と一緒に） | 値型 |
| `PartialEq` / `Eq` | `==`、`assert_eq!` | できる | `__eq__` / `equals()` |
| `Hash` | `HashMap` のキー | できる | `__hash__` / `hashCode()` |
| `PartialOrd` / `Ord` | `<`、`sort()`、`BTreeMap` のキー | できる | `__lt__` / `Comparable` |
| `Default` | `T::default()`、`..Default::default()` | できる | 引数なしコンストラクタ |
| `From` / `Into` | `T::from(x)`、`x.into()`、`?` での変換 | できない | 変換用コンストラクタ |
| `FromStr` | `s.parse::<T>()` | できない | `valueOf(String)` |
| `AsRef<T>` | `x.as_ref()` で `&T` を借りる | できない | `os.PathLike` / インターフェース型の引数 |
| `Iterator` | `for`、`map`、`filter` などの全メソッド | できない | `__iter__` / `Iterator` |
| `Drop` | スコープ終了時の後始末 | できない | `with`・`__exit__` / try-with-resources |
