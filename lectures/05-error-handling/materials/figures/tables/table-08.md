# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `parse_line_accepts_valid` | 正しい行を解析する。小文字のレベルも読む | 区切りの前後を取り違える | 授業内 |
| `parse_line_reports_reason_and_line` | 理由の種類と、渡した行番号を返す | 行番号を固定値で返す。理由を一種類にまとめる | 授業内 |
| `stop_policy_returns_first_error` | 空行も数えた行番号で止まる | 0始まり、空行を数えない | 授業内 |
| `skip_policy_collects_errors` | 続ける方針で理由を集める | 黙って捨てる | 授業内 |
| `display_messages_are_readable` | 利用者向けの表示 | `Debug` 表示を返す | 授業内 |
| `missing_file_keeps_path_and_source` | ファイル名と元の `io::Error` を残す | `unwrap` でパニックする。`source` をつながない | 授業内 |
| `comments_are_not_errors` | `#` 行は失敗にしない | 注釈行を解析しようとする | 事後課題 |
| `default_policy_is_stop` | 既定の方針は止める | 既定を続ける方針にする | 事後課題 |
| `parse_error_converts_into_load_error` | `?` で `LoadError::Parse` になる | `From` を用意しない | 事後課題 |
| `skip_policy_never_fails` | 続ける方針は `Err` を返さない | 全行不正で `Err` にする | 事後課題 |
