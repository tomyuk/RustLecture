# 第12回 検証記録

Author: Tomoyuki Kano / 2026-12-13

検証環境：macOS aarch64、rustc 1.95.0、Rust edition 2024。[機械可読の詳細](validation-results.json)に35項目、全成功を記録した。

完成例と解答は各10件、計20件の通常テストが成功。fmt、check、Clippy、標準出力の照合を確認した。配布starterはcheck成功、testは0成功・6失敗・4保留という期待した初期状態。診断例1本は想定のコンパイルエラーで拒否された。本文の独立例4本はコンパイル・実行に成功した。

図3点と表3点をPNGで本文へ組み込み、SVGと表のMarkdownを保存。本文と解答・テストの一致、18枚の投影原稿、ローカル参照先を検査した。

[初回のRed](red-evidence.json)を保存した。第11/12回の契約は表記のRefactor後、PATH互換性の監査で改訂しており、現行契約の履歴は[contracts](../contracts/frozen.json)を参照する。初回Redは当時のテストでの記録である。

```sh
python3 shared/scripts/verify-lesson.py 12
python3 shared/scripts/verify-ai-course.py
```

上記はリポジトリルートで実行する。第11/12回のCLI終了コードと候補の追加検証は[AI編の共通記録](../../../docs/mdes/evidence/ai-course.json)を参照。ホストの検証成功はact、GitHubレビュー、統合・Releaseの成功ではない。[全体監査](../../../docs/mdes-alignment-audit.md)に未達条件を記した。実AIの性能、実授業の理解度・所要時間、全OSの互換性は未測定。
