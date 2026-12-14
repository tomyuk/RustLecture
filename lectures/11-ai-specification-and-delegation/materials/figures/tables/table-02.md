# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `parse_args` | 旧形式PATHと、新形式--min-level LEVEL PATHを受け付ける。既定はINFO。未知のレベル、引数不足・過多、--min-level単独を拒否する。パスはOsStringから保持する。 |
| `summarize_filtered` | まず全行をparse_textで検証し、その後、minimum以上だけ集計する。抽出で除外される行の不正も、元の行番号を付けてErrにする。 |
