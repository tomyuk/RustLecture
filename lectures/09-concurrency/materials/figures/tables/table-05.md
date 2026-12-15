# 配布コードを読む

| 関数 | 方式 | 結果の順序 | 失敗の扱い |
| --- | --- | --- | --- |
| `app::load_all`（`--mode sequential`） | `iter().map(load)` | 入力順 | 最初の失敗で止まる |
| `batch::load_scoped`（`--mode scoped`） | ファイルごとに `scope.spawn`、入力順に `join` | 入力順 | 入力順で最初の失敗。残りは scope が `join` する |
| `batch::load_rayon`（`--mode rayon`） | `par_iter().map(load)` | 入力順 | 入力順で最初の失敗 |
