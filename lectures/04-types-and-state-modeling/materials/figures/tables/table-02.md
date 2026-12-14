# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `state_label` | 参照で状態を読み、全状態をmatchする。文字列リテラルを返すので所有するStringを作らない。 |
| `completed_count` | DoneのcountだけSomeで返す。0も正常な完了件数なのでNoneへ置き換えない。 |
| `finish` | 引数レコード列の長さをDoneのデータにする。Pending等のフラグと件数を別に持たない。 |
