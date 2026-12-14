# 9. 今回のAPIを一つずつ読む

| API | 契約と実装上の要点 |
| --- | --- |
| `parse_line` | split_onceで形式を分け、列挙したレベル以外を拒否し、空メッセージを拒否する。入力の行番号をエラーへ残す。 |
| `parse_text` | linesの各行へ1始まりの番号を付け、Resultのcollectで最初のErrを返す。空ファイルでは行がないので成功する。 |
| `load_records` | read_to_stringのI/O失敗とparse_textの解析失敗を?で伝播し、FromでLoadErrorへ包む。失敗を空のVecに変換しない。 |
