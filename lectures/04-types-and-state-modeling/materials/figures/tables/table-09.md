# 受け入れ条件

| テスト | 確かめる振る舞い |
| --- | --- |
| `debug_level_is_accepted` | `DEBUG` の行を受け付け、完了の行に件数が出る |
| `level_label_ignores_case` | `debug`・`Warn` のような表記も受け付ける |
| `up_to_three_rejections_still_finish` | 不正な行3行までは完了。コメントと空行は数えない |
| `fourth_rejection_aborts` | 4行目の不正な行で中断し、それより後を読まない。終了コード1 |
| `empty_input_finishes_with_zero` | 空の入力は0件で完了 |
