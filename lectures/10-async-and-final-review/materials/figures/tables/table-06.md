# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `all_within_limit` | 結果が入力の順（`slow`、`fast`） | 終わった順のまま返す | 授業内 |
| `slow_source_times_out` | 期限100msで `slow` だけ `TimedOut` | 期限を無視する・全体を失敗にする | 授業内 |
| `runs_concurrently` | 500msの待ち三つが600ms未満で終わる | 順に `await` する | 授業内 |
| `missing_source_is_io_error` | ない名前で `Io`、名前を保持 | パニックする・名前を落とす | 授業内 |
| `parse_error_keeps_name` | `broken: 2行目: ..` と表示 | 元の `ParseError` だけを返す | 授業内 |
| `deadline_returns_partial_results` | 締め切り100msで `done=[fast]`、`pending=[slow]` | 締め切りの後も待ち続ける | 授業内 |
| `deadline_long_enough_for_all` | 締め切りが長ければ全件が入力の順 | 終わった順のまま返す | 事後課題 |
| `skip_policy_in_async_path` | `Policy::Skip` で不正な行が `rejected` へ | `Policy` を固定で渡す | 事後課題 |
| `file_fetch_reads_fixture` | 実際のファイルを `FileFetch` で読める | 同期の `std::fs` で読んで止める | 事後課題 |
| `cli_timeout_flag_uses_async_path` | `--timeout-ms` で順次版と同じ集計 | 引数を無視する | 事後課題 |
