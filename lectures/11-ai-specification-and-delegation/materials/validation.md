# 第11回 検証記録

Author: Tomoyuki Kano / 2026-12-14

検証環境：Linux x86_64、rustc 1.100.1、Rust edition 2024。機械可読の詳細は[validation-results.json](validation-results.json)。

完成例と動作例のテストがすべて成功し、fmt・check・Clippy・標準出力と終了コード（3）の照合を確認した。配布 starter は check 成功、`cargo test --test requirements` は3件成功・3件失敗・4件保留という期待した初期状態。診断例1本は E0004 で拒否された。本文の独立例と Python・Ruby・Java の比較例は実行に成功した。

[初回のRed](red-evidence.json)は、凍結した契約（`contracts/acceptance.rs.in`、sha256 は [frozen.json](../contracts/frozen.json)）を starter に当てた記録である。第12回は同じ契約を使い、第13回で ADR に基づいて改訂する。

```sh
python3 shared/scripts/verify-lesson.py 11
python3 shared/scripts/verify-ai-course.py
```

上記はリポジトリルートで実行する。第12回の提案3件の判定を含む AI 編の共通記録は[ai-course.json](../../../docs/mdes/evidence/ai-course.json)を参照。ホストでの検証の成功は、GitHub 上のレビュー・統合・リリースの成功を意味しない。実AIの性能、実授業の理解度・所要時間、Windows での終了コードの扱いは未測定。
