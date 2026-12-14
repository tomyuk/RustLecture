# 第10回：非同期処理と総合レビュー

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Rust edition 2024

待ち時間のある処理をどう構成し、完成した設計をどう評価するか。

`logsum` に、待ち時間の上限つきの非同期の読み込みを加える。読み込み元を `Fetch` trait で差し替え、`JoinSet` で同時に読み、`timeout` と `select!` で待ちすぎないようにする。テストは Tokio の仮想時刻で動く。

## 読む順序

1. [事前準備](assignments/preparation.md)。
2. [講義本文](materials/textbook.md)と[ハンズオン](materials/hands-on.md)。
3. [演習](exercises/README.md)と診断の予測。
4. [理解確認](materials/review-questions.md)と[事後課題](assignments/homework.md)。
5. 取り組み後に[解答と設計理由](solutions/README.md)。

## 配置

- materials/：詳細本文、PNG図表、スライド原稿、講師進行、検証。
- examples/demo/：完成した動作例とテスト。
- examples/diagnostics/：意図的な失敗例と期待する診断。
- exercises/starter/：受講者が実装する独立したCargoプロジェクト。
- solutions/reference/：完成例、全10テスト、実行入口。
- assignments/：事前・事後課題と提出テンプレート。

初期状態はcheck成功、testは0件成功・6件失敗・4件保留。未実装のtodo!による失敗は、配布時に意図した状態です。

[シラバス](syllabus.md) / [スライド](materials/slides.md) / [講師ガイド](materials/instructor-guide.md) / [検証記録](materials/validation.md)

[講座全体へ](../../README.md)

## MDESとの接続

[この回のManifest・Design・Evolve・Sustain](mdes.md)と[全体の監査](../../docs/mdes-alignment-audit.md)を参照する。教材の整備と実際の統合・リリースの適合は別に確認する。
