# RustLecture

Python・Ruby・Javaなどでの開発経験者向けRust講座。全13回、各120分。

構文の習得に加え、所有権・借用・型による状態表現・エラー処理・並行処理を、共通のコマンドラインツール `logsum` を第3回から第13回まで育てながら学ぶ。第11〜13回では、同じ `logsum` に生成AIと協働して機能を加え、要求・検証・レビュー・統合の進め方を学ぶ。最終成果物は第13回に発表する。

- Author: Tomoyuki Kano
- 作成日: 2026-12-13 / 改訂: 2026-12-14（第2次改稿）
- 状態: 全13回の教材本文・PNG図表・Rustコード・演習・解答・課題を配置済み。実受講者での時間・理解度の検証は未実施。

## 読む順序

1. [カリキュラム構成案](docs/curriculum.md)：対象、到達目標、講座構成、教え方。
2. [全13回のシラバス](docs/syllabus.md)：各回の到達目標、授業進行、演習、課題、評価基準。
3. [最終課題と評価方法](docs/assessment.md)：必須要件、提出物、配点、品質確認。
4. 各回のREADMEとシラバス：教材の配置と、その回の授業設計。

## 各レクチャー

| 回 | テーマ | シラバス |
| --- | --- | --- |
| 1 | [Rustの全体像と開発の基本](lectures/01-rust-and-cargo/README.md) | [詳細](lectures/01-rust-and-cargo/syllabus.md) |
| 2 | [所有権とムーブ](lectures/02-ownership-and-moves/README.md) | [詳細](lectures/02-ownership-and-moves/syllabus.md) |
| 3 | [借用・スライス・ライフタイム](lectures/03-borrowing-and-lifetimes/README.md) | [詳細](lectures/03-borrowing-and-lifetimes/syllabus.md) |
| 4 | [型によるデータと状態の表現](lectures/04-types-and-state-modeling/README.md) | [詳細](lectures/04-types-and-state-modeling/syllabus.md) |
| 5 | [エラー処理と入力境界](lectures/05-error-handling/README.md) | [詳細](lectures/05-error-handling/syllabus.md) |
| 6 | [trait・ジェネリクス・責任分割](lectures/06-traits-and-generics/README.md) | [詳細](lectures/06-traits-and-generics/syllabus.md) |
| 7 | [コレクション・イテレータ・クロージャ](lectures/07-collections-and-iterators/README.md) | [詳細](lectures/07-collections-and-iterators/syllabus.md) |
| 8 | [アプリケーション構成と品質保証](lectures/08-project-structure-and-quality/README.md) | [詳細](lectures/08-project-structure-and-quality/syllabus.md) |
| 9 | [並行処理と共有状態](lectures/09-concurrency/README.md) | [詳細](lectures/09-concurrency/syllabus.md) |
| 10 | [非同期処理と総合レビュー](lectures/10-async-and-final-review/README.md) | [詳細](lectures/10-async-and-final-review/syllabus.md) |
| 11 | [AI協働の要求定義と実装委任](lectures/11-ai-specification-and-delegation/README.md) | [詳細](lectures/11-ai-specification-and-delegation/syllabus.md) |
| 12 | [AI生成コードの検証とデバッグ](lectures/12-ai-verification-and-debugging/README.md) | [詳細](lectures/12-ai-verification-and-debugging/syllabus.md) |
| 13 | [AI協働のレビュー、統合、Sustain](lectures/13-ai-review-and-mdes-sustain/README.md) | [詳細](lectures/13-ai-review-and-mdes-sustain/syllabus.md) |

## ディレクトリの役割

| パス | 用途 |
| --- | --- |
| docs/ | カリキュラム、全体シラバス、評価方法 |
| lectures/01-.../ 〜 lectures/13-.../ | 各回のシラバスと教材 |
| 各回の materials/ | 講義資料・スライド原稿 |
| 各回の examples/ | 動作例・コンパイル診断の例 |
| 各回の exercises/ | 演習問題・スターターコード・テスト |
| 各回の solutions/ | 解答例・設計上の説明 |
| 各回の assignments/ | 事前・事後課題の詳細 |
| project/logsum/ | 最終課題の作業起点（第10回の完成例） |
| shared/data/ | 共通の入力データとテスト用データ |
| shared/templates/ | 教材や課題の共通テンプレート |

各配置先はREADMEで用途と作成状況を示す。各回のexercises/starterは受講者が実装するための未完成コードであり、初期状態のテストは意図的に失敗する。

## 文書の更新

各回の詳細はlectures配下のsyllabus.mdで管理する。docs/syllabus.mdは全体を通読するためのまとめで、`python3 shared/scripts/build-syllabus.py` で各回のシラバスから生成する。講座構成や評価方法を変更する場合は、関連する文書とREADMEも確認する。

## ツールチェーンと依存の運用

- 全13回で edition 2024 を採用する。検証環境と CI は rustc 1.100.1。すべての package が `rust-version = "1.100"` を宣言する。
- 依存クレートは使う回の演習で実装する：thiserror =2.0.21・anyhow =1.0.105（第5回〜）、clap =4.6.10（第8回〜）、rayon =1.12.0（第9回〜）、tokio =1.54.1（第10回〜）。版は Cargo.toml で固定し、Cargo.lock を収録する。初回のビルドでは crates.io からの取得が必要。
- 開講のたびに、その時点の安定版の rustc で全回を再検証し、CI の版（`.github/workflows/course-ci.yml`）、各 package の `rust-version`、各回の validation.md の環境を同時に更新する。検証は `python3 shared/scripts/ci.py --mode full`。
- 課題の提出方法、合格点、発表の人数と時間配分は開講時に決める。

## 受講者向けの教材と、作成側の記録

受講者が読むのは、各回のフォルダ（README・materials・examples・exercises・solutions・assignments）と、docs/ の curriculum.md・syllabus.md・assessment.md、project/ である。

docs/mdes-workflow.md、docs/mdes-alignment-audit.md、docs/materials-validation.md、docs/mdes/、各回の mdes.md と validation.md、shared/scripts/ は、教材の作成と検証の記録で、受講に必要ない。MDES と T-RDE の用語は第11〜13回の本文で説明している。

この講座はKMCS-macosの実装とは独立した教材として管理する。

## MDESへの対応

第1〜10回をRust基礎編、第11〜13回をAI協働・MDES実践編とする。全回の`mdes.md`でManifest–Design–Evolve–Sustainをたどる。

- [MDESの進め方](docs/mdes-workflow.md)
- [全体適合性監査](docs/mdes-alignment-audit.md)
