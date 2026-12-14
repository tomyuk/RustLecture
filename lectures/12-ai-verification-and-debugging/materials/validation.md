# 第12回 検証記録

Author: Tomoyuki Kano / 2026-12-14

検証環境：Linux x86_64、rustc 1.100.1、Rust edition 2024。機械可読の詳細は[validation-results.json](validation-results.json)。

完成例と動作例のテストがすべて成功し、fmt・check・Clippy・標準出力と終了コード（3）の照合を確認した。配布 starter は check 成功、`cargo test --test requirements` は5件成功・1件失敗（`higher_levels_also_count`）・4件保留という期待した初期状態。`--include-ignored` では `skipped_lines_never_count` も失敗する。診断例1本は E0599 で拒否された。本文の独立例と Python・Ruby・Java の比較例は実行に成功した。

三つの提案は、第11回の starter の複製に当て、複製ごとに別の `CARGO_TARGET_DIR` で契約を実行した。exit-early は3件、count-rejected は1件失敗し、extra-clone は10件成功した。extra-clone は既定の Clippy（`-D warnings`）でも指摘されない。

凍結した契約は第11回と同じ（[frozen.json](../contracts/frozen.json)）。

```sh
python3 shared/scripts/verify-lesson.py 12
python3 shared/scripts/verify-ai-course.py
```

上記はリポジトリルートで実行する。ホストでの検証の成功は、GitHub 上のレビュー・統合・リリースの成功を意味しない。
