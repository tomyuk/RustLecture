# 10.4 配布コードの短いmatchを読む

| maximumの状態 | 追加の条件 | matchが返す整数 |
| --- | --- | --- |
| `Some(current)` | `current > value` | current |
| `Some(current)` | `current <= value` | value |
| `None` | 最大値がまだない | value |
