# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `summary_counts_levels` | レベル別と読み飛ばしを数える | `match` の腕の取り違え。`rejected` を数えない | 授業内 |
| `summary_display` | 決まった一行の形式 | `Debug` 表示を使う | 授業内 |
| `memory_sink_records_publish` | メモリに一件残る。`let Ok(()) =` が書ける | `Error` を `io::Error` にする | 授業内 |
| `text_sink_writes_one_line` | `Vec<u8>` へ同じ形式で書く | 出力先ごとに形式がずれる | 授業内 |
| `empty_summary_is_still_published` | 0件でも出力する | 空なら何も書かない | 授業内 |
| `total_counts_accepted_only` | 合計に読み飛ばしを含めない | `rejected` も足す | 授業内 |
| `sink_errors_reach_caller` | 書き込みの失敗が `Err` で返る | 失敗を捨てて `Ok` を返す | 事後課題 |
| `dyn_sink_selected_at_runtime` | `&mut dyn` 経由で書ける | 関連型を固定しない | 事後課題 |
| `dyn_sink_propagates_error` | `dyn` 経由でも失敗が返る | `publish_dyn` だけ失敗を捨てる | 事後課題 |
| `default_summary_is_zero` | `Default` は全部0 | 手書きの初期値の取り違え | 事後課題 |
