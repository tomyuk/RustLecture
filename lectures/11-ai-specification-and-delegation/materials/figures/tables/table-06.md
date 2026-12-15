# Test First：契約を外から書く

| テスト | 受け入れ条件 | 段階 |
| --- | --- | --- |
| `without_fail_on_errors_still_exit_0` | 2（既存の終了コードを保つ） | 授業内 |
| `fail_on_error_exits_3_after_full_report` | 1（出力の後に3） | 授業内 |
| `threshold_not_reached_exits_0` | 1（基準に届かなければ0） | 授業内 |
| `higher_levels_also_count` | 1（「以上」の意味） | 授業内 |
| `parse_failure_wins_over_fail_on` | 3（読み込みの失敗を優先） | 授業内 |
| `unknown_level_is_usage_error` | 3（使い方の誤りは2） | 授業内 |
| `skipped_lines_never_count` | 4（読み飛ばした行を数えない） | 事後課題 |
| `any_file_can_trigger` | 5（複数ファイル） | 事後課題 |
| `every_load_path_agrees` | 5（`--mode`・`--timeout-ms`） | 事後課題 |
| `json_output_is_unchanged` | 非目標（出力の形式を変えない） | 事後課題 |
