# 採用の前に、契約を全件実行する

| 提案 | 結果 | 失敗したテスト |
| --- | --- | --- |
| exit-early | 7件成功・3件失敗 | `fail_on_error_exits_3_after_full_report`、`any_file_can_trigger`、`json_output_is_unchanged` |
| count-rejected | 9件成功・1件失敗 | `skipped_lines_never_count` |
| extra-clone | 10件成功 | なし |
