# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `select` | iterで共有参照を取り、minimum以上を残してVec<&Record>へ集める。元のRecordは複製せず、入力が保持する内容を借りる。 |
| `count_loop` | HashMapのentryで初期値0を作り、各レベルを1ずつ増やす。存在しないキーを添字で決め付けない。 |
| `count_iter` | foldの初期状態を空のHashMapとし、各反復で更新したmapを返す。loop版と意味を合わせる。 |
| `redact` | iter_mutで要素への可変参照を得る。Vecの長さを変えず、Errorのmessageだけ置き換える。 |
| `into_messages` | into_iterでRecordを所有値として取り出す。r.messageをムーブしてVec<String>に集める。 |
