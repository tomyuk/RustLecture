# 配布コードを読む：logsum に `model` を足す

| 名前 | 種類 | 役割 | この回の論点 |
| --- | --- | --- | --- |
| `Level` | `enum`（データなし） | 重要度 | `derive` 一式、`Copy`、並び順で比較できる `Ord` |
| `Level::from_label` | 関連関数 | 表記からレベルを得る | 不明な表記を `None` で表す |
| `Level::label` | メソッド | 出力用の表記 | `&'static str` を返せる理由 |
| `Record` | `struct` | ログの一行 | `String` で所有する。`from_view` で複製を一か所に集める |
| `RunState` | `enum`（データあり） | 処理の進み具合 | 状態ごとのデータ。終わった処理は再開しない |
| `read_records` | 関数 | 本文全体を読む | `Option` の連鎖（`and_then`）と状態の更新 |
