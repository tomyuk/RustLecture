# テストは何を確かめているか

| テスト名 | 期待する振る舞い | 見つけたい誤実装 | 段階 |
| --- | --- | --- | --- |
| `scoped_keeps_input_order` | 件数が `[6, 2, 2]` の順 | 終わった順につなげる | 授業内 |
| `rayon_keeps_input_order` | 件数が `[6, 2, 2]` の順 | `for_each` と `Mutex<Vec>` で集める | 授業内 |
| `scoped_and_rayon_agree` | 二方式の合算結果が一致 | 片方だけ `Policy` を渡し忘れる | 授業内 |
| `first_failure_in_input_order` | 2番目と4番目が失敗したら2番目 | 先に終わったスレッドの失敗を返す | 授業内 |
| `merge_moves_all_records` | 合算して10件・不正1行 | 不正な行の記録を落とす | 授業内 |
| `cli_modes_print_same_report` | 三モードの標準出力が一致 | `--mode` の分岐を忘れる | 授業内 |
| `empty_path_list` | 入力なしで空の `Vec` | 空のときに待ち続ける・パニックする | 事後課題 |
| `many_files_scoped` | 64ファイルで128件 | 固定長の配列や上限で断る | 事後課題 |
| `rayon_reports_parse_error` | 不正な行で `LoadError::Parse`（2行目） | 失敗を `unwrap` でパニックにする | 事後課題 |
| `paths_are_borrowed_not_moved` | 呼んだ後も `paths` を使える | シグネチャを `Vec<PathBuf>` に変える | 事後課題 |
