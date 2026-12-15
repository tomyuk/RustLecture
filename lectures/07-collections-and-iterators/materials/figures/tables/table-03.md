# よく使うアダプタと消費メソッド

| 種類 | メソッド | 働き |
| --- | --- | --- |
| 選ぶ | `filter`、`take`、`skip`、`take_while` | 条件や位置で要素を選ぶ |
| 変える | `map`、`filter_map`、`flat_map` | 要素を別の値に変える。`filter_map` は `None` を捨てる |
| 位置 | `enumerate`、`zip`、`rev`、`windows`（スライス） | 番号を付ける、二つの列を組にする |
| 調べる | `any`、`all`、`find`、`position` | 条件を満たすものがあるか。見つかれば止まる |
| 集計 | `count`、`sum`、`max_by_key`、`min_by_key` | 一つの値にまとめる |
| 畳み込む | `fold` | 途中の値を持ち回して一つにまとめる |
| 集める | `collect`、`partition` | コレクションに集める |
