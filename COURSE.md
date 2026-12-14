# RustLecture

Python・Ruby・Javaなどでの開発経験者向けRust講座。全13回、各120分。

構文の習得に加え、所有権・借用・型による状態表現・エラー処理・並行処理を、共通のコマンドラインツールを作りながら学ぶ。

- Author: Tomoyuki Kano
- 作成日: 2026-12-13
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
| 13 | [AI協働のT-RDE監査とMDESの継続](lectures/13-ai-review-and-mdes-sustain/README.md) | [詳細](lectures/13-ai-review-and-mdes-sustain/syllabus.md) |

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
| project/ | 講座を通じて育てる共通演習プロジェクト |
| shared/data/ | 共通の入力データとテスト用データ |
| shared/templates/ | 教材や課題の共通テンプレート |

各配置先はREADMEで用途と作成状況を示す。各回のexercises/starterは受講者が実装するための未完成コードであり、初期状態のテストは意図的に失敗する。

## 文書の更新

各回の詳細はlectures配下のsyllabus.mdで管理する。docs/syllabus.mdは全体を通読するためのまとめであり、更新時は対応する内容を同期する。講座構成や評価方法を変更する場合は、関連する文書とREADMEも確認する。

## 後続の教材作成で決める事項

- 全13回でedition 2024を採用。検証ツールチェーンは[第1回](lectures/01-rust-and-cargo/materials/validation.md)と[第2回](lectures/02-ownership-and-moves/materials/validation.md)の検証記録を参照する。検証環境はrustc 1.100.1。CIも1.100.1を指定する（第1〜13回の検証記録 validation.md の一部は、改稿前の1.95.0での記録）。開講時に更新する場合は全回を再検証する。
- 共通ログの入力形式、データ、各回のスターターを整備済み。詳細はshared/data/と各回の課題を参照する。
- 第10回のランタイムはTokio =1.54.1（rt・time・test-util）に決定。実サービスへの通信は必須にしない。
- 課題の提出方法、合格点、発表の人数と時間配分。

この講座はKMCS-macosの実装とは独立した教材として管理する。

## MDESへの対応

第1〜10回をRust基礎編、第11〜13回をAI協働・MDES実践編とする。全回の`mdes.md`でManifest–Design–Evolve–Sustainをたどる。

- [MDESの進め方](docs/mdes-workflow.md)
- [全体適合性監査](docs/mdes-alignment-audit.md)
