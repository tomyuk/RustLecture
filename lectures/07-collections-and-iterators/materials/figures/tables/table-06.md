# `HashMap`・`BTreeMap`・`HashSet`

| 型 | 探す速さ | 反復の順序 | キーに必要な trait |
| --- | --- | --- | --- |
| `HashMap<K, V>` | 平均で一定時間 | 決まっていない（実行ごとに変わりうる） | `Hash + Eq` |
| `BTreeMap<K, V>` | 要素数の対数 | キーの昇順 | `Ord` |
| `HashSet<T>` / `BTreeSet<T>` | 同上 | 同上 | 同上 |
