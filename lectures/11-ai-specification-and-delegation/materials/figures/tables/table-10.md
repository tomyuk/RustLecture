# テストは何を確かめているか

| テスト | 見つけたい誤実装 |
| --- | --- |
| `without_fail_on_errors_still_exit_0` | `--fail-on` がなくても ERROR で3を返す |
| `fail_on_error_exits_3_after_full_report` | 判定してすぐ終了し、結果を出力しない |
| `threshold_not_reached_exits_0` | 基準に届かなくても3を返す |
| `higher_levels_also_count` | `==` で比べ、上のレベルを数えない |
| `parse_failure_wins_over_fail_on` | 読めたところまでで判定して3を返す |
| `unknown_level_is_usage_error` | レベルを文字列で受け取り、実行時の失敗（1）にする |
| `skipped_lines_never_count` | 読み飛ばした行を ERROR 相当として数える |
| `any_file_can_trigger` | 最後のファイルだけで判定する |
| `every_load_path_agrees` | 一部の経路（非同期など）で判定を忘れる |
| `json_output_is_unchanged` | JSON に判定の結果を足し、機械が読む形式を変える |
