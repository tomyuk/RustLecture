# 第11回：AI協働の要求定義と実装委任

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改訂: 2026-12-14 / 120分 / Rust edition 2024

AIへ何を委ね、何を仕様と検証の基準として人の手に残すか。

総合レビューの改善候補から「CIで ERROR を見落とさない」を選び、`logsum` に `--fail-on LEVEL` を加える。実装の前に Manifest・既存の契約・ADR・受け入れテストを書き、テストを凍結してから、AIへの依頼文と `src/gate.rs` の実装に進む。

## 読む順序

1. [事前準備](assignments/preparation.md)。
2. [講義本文](materials/textbook.md)と[ハンズオン](materials/hands-on.md)。
3. [演習](exercises/README.md)と診断の予測。
4. [理解確認](materials/review-questions.md)と[事後課題](assignments/homework.md)。
5. 取り組み後に[解答と設計理由](solutions/README.md)。

## 配置

- materials/：講義本文、PNG図、スライド原稿、講師進行、検証。
- examples/demo/：完成した動作例とテスト。
- examples/diagnostics/：意図的な失敗例と期待する診断。
- exercises/starter/：受講者が実装する独立した Cargo プロジェクト。
- solutions/reference/：完成例と全テスト。
- contracts/：凍結した受け入れ契約と sha256。
- assignments/：事前・事後課題と提出テンプレート。

初期状態は check 成功、`cargo test --test requirements` は3件成功・3件失敗・4件保留。失敗は未実装の `todo!` によるもので、配布時に意図した状態。

[シラバス](syllabus.md) / [スライド](materials/slides.md) / [講師ガイド](materials/instructor-guide.md) / [検証記録](materials/validation.md)

[講座全体へ](../../README.md)

## MDESとの接続

[この回の Manifest・Design・Evolve・Sustain](mdes.md)と[全体の監査](../../docs/mdes-alignment-audit.md)を参照する。用語は本文の中で説明している。
