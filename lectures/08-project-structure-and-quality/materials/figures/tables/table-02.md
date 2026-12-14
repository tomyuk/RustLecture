# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `summarize_text` | parserへ文字列を渡し、成功したレコードをengineへ渡す。ファイルへ依存しない入口を公開する。 |
| `run_path` | inputの読取、summarize_text、outputの書込を順に呼ぶ。解析前に成功メッセージを出力しない。 |
