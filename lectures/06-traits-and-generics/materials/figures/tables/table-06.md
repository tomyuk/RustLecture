# 配布コードを読む：logsum に `summary` と `sink` を足す

| 名前 | 種類 | 役割 | この回の論点 |
| --- | --- | --- | --- |
| `Summary` | 構造体 | レベル別の件数と読み飛ばした数 | `Copy`、`Default`、`Display` で形式を一か所に |
| `Summary::from_parsed` | 関連関数 | 読み込み結果から集計 | 構造体更新記法 `..` |
| `Summary::from_records` | 関連関数 | 記録の列から集計 | 入出力を含まない。`match` に全バリアント |
| `SummarySink` | trait | 出力先の約束 | 関連型 `Error`、`&mut self` |
| `MemorySink` | 構造体 | テスト用の出力先 | `Error = Infallible` |
| `WriterSink<W>` | 構造体 | 任意の `Write` を包む | 合成、書き込みの失敗を返す |
| `publish` | 関数 | 出力先へ渡す | ジェネリクス、`S::Error` |
| `publish_dyn` | 関数 | 同上を trait object で | 関連型の固定 |
