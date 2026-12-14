# 第13回 検証記録

Author: Tomoyuki Kano / 2026-12-14

検証環境：Linux x86_64、rustc 1.100.1、Rust edition 2024。機械可読の詳細は[validation-results.json](validation-results.json)。

完成例と動作例のテストがすべて成功し、fmt・check・Clippy・標準出力と終了コード（3）の照合を確認した。配布 starter は check 成功、`cargo test --test requirements` は5件成功・1件失敗（`json_reports_fail_on_only_when_given`）・4件保留という期待した初期状態。診断例1本は E0004 で拒否された。本文の独立例と Python・Ruby・Java の比較例は実行に成功した。

改訂した契約の sha256 は [frozen.json](../contracts/frozen.json) に記録し、`previous_sha256` が第11回の契約と一致することを verify-ai-course.py で確かめた。

```sh
python3 shared/scripts/verify-lesson.py 13
python3 shared/scripts/verify-ai-course.py
```

上記はリポジトリルートで実行する。ホストでの検証の成功は、GitHub 上のレビュー・統合・リリースの成功を意味しない。
