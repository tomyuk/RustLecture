# 第12回：AI生成コードの検証とデバッグ

Author: Tomoyuki Kano

作成日: 2026-12-13 / 改訂: 2026-12-14 / 120分 / Rust edition 2024

生成物の説明に頼らず、何を根拠に正しさを判断するか。

第11回で凍結した `--fail-on` の契約を変えずに、AIから受け取った三つの提案（差分）と、不具合を含む `gate.rs` を検証する。契約を `--include-ignored` まで含めて実行し、失敗を読み、反例を小さくして原因を直し、回帰テストを別のファイルに置く。

## 読む順序

1. [事前準備](assignments/preparation.md)。
2. [講義本文](materials/textbook.md)と[ハンズオン](materials/hands-on.md)。
3. [演習](exercises/README.md)と診断の予測。
4. [理解確認](materials/review-questions.md)と[事後課題](assignments/homework.md)。
5. 取り組み後に[解答と設計理由](solutions/README.md)。

## 配置

- materials/：講義本文、PNG図、スライド原稿、講師進行、検証。
- examples/demo/：完成した動作例と、反例を縮める例（minimize）。
- examples/proposals/：第11回の starter に当てる三つの差分。
- examples/diagnostics/：意図的な失敗例と期待する診断。
- exercises/starter/：不具合を含む `gate.rs` を持つ Cargo プロジェクト。
- solutions/reference/：完成例、凍結した契約、回帰テスト。
- contracts/：凍結した受け入れ契約（第11回と同じ）。
- assignments/：事前・事後課題と提出テンプレート。

初期状態は check 成功、`cargo test --test requirements` は5件成功・1件失敗・4件保留。失敗は starter の不具合によるもので、配布時に意図した状態。

[シラバス](syllabus.md) / [スライド](materials/slides.md) / [講師ガイド](materials/instructor-guide.md) / [検証記録](materials/validation.md)

[講座全体へ](../../README.md)

## MDESとの接続

[この回の Manifest・Design・Evolve・Sustain](mdes.md)と[全体の監査](../../docs/mdes-alignment-audit.md)を参照する。用語は本文の中で説明している。
