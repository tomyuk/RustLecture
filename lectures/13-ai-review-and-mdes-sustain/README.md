# 第13回：AI協働のレビュー、統合、Sustain

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改訂: 2026-12-14 / 120分 / Rust edition 2024

AIが関わった変更を、何を根拠に統合し、何を次の開発へ残すか。

第12回の検証結果を T-RDE の六つの観点と四つの判定にまとめ、新しい要求（JSON に件数を入れたい）に基づいて凍結した契約を ADR-0002 で改訂する。`logsum` の JSON に `fail_on` を加え、作業PRとリリースPRの判断、Sustain の記録を書き、最終成果物を発表する。

## 読む順序

1. [事前準備](assignments/preparation.md)と[最終成果物の発表と相互レビュー](assignments/final-presentation.md)。
2. [講義本文](materials/textbook.md)と[ハンズオン](materials/hands-on.md)。
3. [演習](exercises/README.md)と診断の予測。
4. [理解確認](materials/review-questions.md)と[事後課題](assignments/homework.md)。
5. 取り組み後に[解答と設計理由](solutions/README.md)。

## 配置

- materials/：講義本文、PNG図、スライド原稿、講師進行、検証。
- examples/demo/：完成した動作例と、JSON の互換性を示す例（json_compat）。
- examples/diagnostics/：意図的な失敗例と期待する診断。
- exercises/starter/：第12回の完成例に改訂した契約を入れた Cargo プロジェクト。
- solutions/reference/：完成例、改訂した契約、回帰テスト。
- contracts/：改訂した受け入れ契約と、改訂の記録（frozen.json）。
- assignments/：事前・事後課題、提出テンプレート、最終発表の進め方。

初期状態は check 成功、`cargo test --test requirements` は5件成功・1件失敗・4件保留。失敗は JSON への `fail_on` が未実装のためで、配布時に意図した状態。

[シラバス](syllabus.md) / [スライド](materials/slides.md) / [講師ガイド](materials/instructor-guide.md) / [検証記録](materials/validation.md)

[講座全体へ](../../README.md)

## MDESとの接続

[この回の Manifest・Design・Evolve・Sustain](mdes.md)と[全体の監査](../../docs/mdes-alignment-audit.md)を参照する。用語は本文の中で説明している。
