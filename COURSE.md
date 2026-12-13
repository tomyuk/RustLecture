# RustLecture

Python・Javaなどでの開発経験者向けRust講座。全10回、各120分。

構文の習得に加え、所有権・借用・型による状態表現・エラー処理・並行処理を、共通のコマンドラインツールを作りながら学ぶ。

- Author: Tomoyuki Kano
- 作成日: 2026-12-13
- 状態: カリキュラム構成案・シラバス・教材配置先を作成済み。教材本文とRustコードは未作成。

## 読む順序

1. [カリキュラム構成案](docs/curriculum.md)：対象、到達目標、講座構成、教え方。
2. [全10回のシラバス](docs/syllabus.md)：各回の到達目標、授業進行、演習、課題、評価基準。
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

## ディレクトリの役割

| パス | 用途 |
| --- | --- |
| docs/ | カリキュラム、全体シラバス、評価方法 |
| lectures/01-.../ 〜 lectures/10-.../ | 各回のシラバスと教材 |
| 各回の materials/ | 講義資料・スライド原稿 |
| 各回の examples/ | 動作例・コンパイル診断の例 |
| 各回の exercises/ | 演習問題・スターターコード・テスト |
| 各回の solutions/ | 解答例・設計上の説明 |
| 各回の assignments/ | 事前・事後課題の詳細 |
| project/ | 講座を通じて育てる共通演習プロジェクト |
| shared/data/ | 共通の入力データとテスト用データ |
| shared/templates/ | 教材や課題の共通テンプレート |

各配置先はREADMEで用途と作成状況を示す。空のCargoプロジェクトや未完成のコードは追加していない。

## 文書の更新

各回の詳細はlectures配下のsyllabus.mdで管理する。docs/syllabus.mdは全体を通読するためのまとめであり、更新時は対応する内容を同期する。講座構成や評価方法を変更する場合は、関連する文書とREADMEも確認する。

## 後続の教材作成で決める事項

- 使用するRustツールチェーンとedition。
- 共通演習の入力形式、データ、各回のスターターコード。
- 非同期処理に使用するランタイムと依存クレート。
- 課題の提出方法、合格点、発表の人数と時間配分。

この講座はKMCS-macosの実装とは独立した教材として管理する。
