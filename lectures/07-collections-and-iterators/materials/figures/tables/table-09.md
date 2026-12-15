# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `at_least_keeps_order` | 境界の重要度を含み、元の順を保つ | `>` と `>=` の取り違え。並べ替える | 授業内 |
| `at_least_info_returns_all` | INFO以上は全件 | 先頭を飛ばす | 授業内 |
| `count_by_level` | レベル別に数える | `entry` の初期値の誤り。上書き | 授業内 |
| `count_by_any_key` | 任意のキーで数える | キーの型を `Level` に固定する | 授業内 |
| `top_messages_sorted_by_count_then_text` | 件数の降順、同数はメッセージ順 | `HashMap` の順のまま返す | 授業内 |
| `redact_in_place` | その場で書き換え、件数を返す | 新しい列を作って捨てる | 授業内 |
| `top_messages_with_large_n` | 種類より多い `n` でも種類数まで | `n` 件を前提にパニックする | 事後課題 |
| `top_messages_of_empty` | 空なら空 | 先頭要素を前提にする | 事後課題 |
| `redact_empty_word_changes_nothing` | 空の語では何もしない | 全文字の間に `***` を入れる | 事後課題 |
| `at_least_is_lazy` | `next` で一件ずつ取り出せる | `Vec` を作ってから返す | 事後課題 |
