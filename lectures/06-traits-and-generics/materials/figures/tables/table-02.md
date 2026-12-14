# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `summarize` | RecordのLevelを数えてSummaryにまとめる。出力先やI/O失敗をこの計算へ持ち込まない。 |
| `publish` | S: SummarySinkという境界を使い、集計した値をemitへ渡す。戻り値の失敗型はS::Errorで、出力先ごとの型を維持する。 |
| `publish_dyn` | dyn SummarySink<Error=io::Error>を受け取り、集計とemitの呼び出しは同じにする。動的な呼び出しで何を固定する必要があるかを読む。 |
