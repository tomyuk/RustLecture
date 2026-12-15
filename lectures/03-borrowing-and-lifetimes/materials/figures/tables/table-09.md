# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `split_ascii` | 最初の区切りで分ける | 区切りを探さない | 授業内 |
| `split_japanese_and_trim` | 日本語を保持し、前後の空白を除く | バイト位置を固定で切る。`trim` を忘れる | 授業内 |
| `split_rejects_missing_or_empty` | 区切りなし・空の側は `None` | `unwrap` でパニックする。片側だけ検査する | 授業内 |
| `split_keeps_later_separators` | 後続の `|` はメッセージに残す | `split` で全部分ける | 授業内 |
| `split_borrows_from_input` | 戻り値が入力の範囲を指す | `to_owned` で複製する | 授業内 |
| `content_lines_skip_blank_and_comments` | 空行と `#` 行を除く | 空白だけの行を残す | 授業内 |
| `longest_prefers_first_on_tie` | 同じ長さなら先の方 | `>` と `>=` の取り違え | 事後課題 |
| `longest_outlives_views` | スライスを捨てても結果が使える | 寿命注釈を省略する | 事後課題 |
| `longest_of_empty` | 空なら `None` | 先頭要素を `unwrap` する | 事後課題 |
| `normalize_in_place` | 元の `String` が変わる | 新しい値を作って捨てる | 事後課題 |
