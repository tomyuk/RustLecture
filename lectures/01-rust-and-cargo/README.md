# 第1回：Rustの全体像と開発の基本

Author: Tomoyuki Kano

作成日: 2026-12-13

Python・Javaなどの開発経験者を対象とする120分の授業用教材。既存のシラバスに沿い、固定された整数列の件数・合計・最大値を求める。

## 受講者が読む順序

1. [事前準備](assignments/preparation.md)で環境を確認する。
2. [講義テキスト](materials/textbook.md)を読み、[ハンズオン](materials/hands-on.md)を順に実行する。
3. [演習問題](exercises/README.md)に従い、starterでテストを失敗から成功へ変える。
4. [理解確認](materials/review-questions.md)と[事後課題](assignments/homework.md)に取り組む。
5. 演習後に[解答と設計理由](solutions/README.md)を参照する。

## 講師用資料

| 資料 | 内容 |
| --- | --- |
| [シラバス](syllabus.md) | 到達目標、120分の配分、評価基準 |
| [スライド原稿](materials/slides.md) | 18枚の投影用Markdown原稿 |
| [進行ガイド](materials/instructor-guide.md) | 時間配分、問いかけ、想定されるつまずき |
| [解答例](solutions/README.md) | 完成コードの場所、テスト、誤答の分析 |
| [検証記録](materials/validation.md) | 実行した検査と確認範囲 |
| [変更の意味の記録](materials/design-note.md) | 元のシラバスからの具体化と未解決事項 |

## コードの配置

| パス | 用途 | 初期状態 |
| --- | --- | --- |
| examples/demo/ | 変数・式・集計の動作例 | 動作する |
| examples/diagnostics/ | コンパイラの診断を読む例 | 意図的にコンパイルできない |
| exercises/starter/ | 受講者が実装するコードとテスト | 授業内6テスト失敗、事後課題4テスト無視 |
| solutions/reference/ | 授業内と事後課題の完成例 | 全10テスト成功 |
| examples/src/bin/ | 先に作成した講義本文の独立コード例 | 動作する |

各Cargoプロジェクトは独立している。ルートに全体workspaceは作らず、意図的に失敗するstarterを完成例の検証へ混ぜない。

## 受講者の開始コマンド

講座リポジトリのルートから実行する。

```sh
cd lectures/01-rust-and-cargo/exercises/starter
cargo check --locked
cargo test --locked
```

最初のtestの失敗は未実装のtodo!による期待された状態。解答例を配布するタイミングは講師が決める。受講者向けに教材を配布する場合は、必要に応じてsolutionsを除くこと。

## 今回の範囲

講義本文、ハンズオン、投影原稿、講師進行、コード、演習、解答、事前・事後課題を作成した。PPTX/PDF形式の投影資料やLMSへの登録は含まない。

[講座のREADME](../../README.md)

## MDESとの接続

[この回のManifest・Design・Evolve・Sustain](mdes.md)と[全体の監査](../../docs/mdes-alignment-audit.md)を参照する。教材の整備と実際の統合・リリースの適合は別に確認する。
