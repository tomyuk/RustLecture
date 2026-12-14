# RustLecture

Python・Ruby・Javaなどの開発経験者向けRust講座。全13回、各120分。

Author: Tomoyuki Kano

## 教材を開く

- [講座案内・全13回の目次](COURSE.md)
- [第1回：Rustの全体像と開発の基本](lectures/01-rust-and-cargo/README.md)
- [第2回：所有権とムーブ](lectures/02-ownership-and-moves/README.md)
- [第3回：借用・スライス・ライフタイム](lectures/03-borrowing-and-lifetimes/README.md)
- [第4回：型によるデータと状態の表現](lectures/04-types-and-state-modeling/README.md)
- [第5回：エラー処理と入力境界](lectures/05-error-handling/README.md)
- [第6回：trait・ジェネリクス・責任分割](lectures/06-traits-and-generics/README.md)
- [第7回：コレクション・イテレータ・クロージャ](lectures/07-collections-and-iterators/README.md)
- [第8回：アプリケーション構成と品質保証](lectures/08-project-structure-and-quality/README.md)
- [第9回：並行処理と共有状態](lectures/09-concurrency/README.md)
- [第10回：非同期処理と総合レビュー](lectures/10-async-and-final-review/README.md)
- [第11回：AI協働の要求定義と実装委任](lectures/11-ai-specification-and-delegation/README.md)
- [第12回：AI生成コードの検証とデバッグ](lectures/12-ai-verification-and-debugging/README.md)
- [第13回：AI協働のレビュー、統合、Sustain](lectures/13-ai-review-and-mdes-sustain/README.md)
- [カリキュラム](docs/curriculum.md)
- [全体シラバス](docs/syllabus.md)
- [最終課題と評価方法](docs/assessment.md)
- [教材の検証と図表の再生成](docs/materials-validation.md)

全13回の講義資料、PNG図表、動作例、演習コード、解答例、課題を配置済み。各回のREADMEから教材へ進める。学習効果と授業所要時間は実受講者による確認前。

## フォルダ構成

| パス | 内容 |
| --- | --- |
| docs/ | 講座全体の設計・評価方法 |
| lectures/ | 各回の教材。各READMEから本文・演習・画像へ進む |
| 各回の materials/ | 講義テキスト、スライド原稿、操作手順 |
| 各回の examples/ | 動作例とコンパイル診断例 |
| 各回の exercises/ | 演習問題、スターターコード、テスト |
| 各回の solutions/ | 解答コードと設計理由 |
| 各回の assignments/ | 事前準備、事後課題、提出テンプレート |
| project/ | 講座を通じた共通演習の案内 |
| shared/ | 共通データ・テンプレートの配置先 |

## 第1回の動作確認

このリポジトリのルートで実行する。

```sh
cargo run --locked --manifest-path lectures/01-rust-and-cargo/examples/demo/Cargo.toml --bin summary
python3 lectures/01-rust-and-cargo/scripts/verify-materials.py
```

検証スクリプトは配布時の状態を確認する。演習starterの未実装によるテスト失敗と、診断例のコンパイル失敗は期待された結果として検査する。受講者が演習を実装した後は、第1回の案内に従って通常のcargo testを使う。

## MDESへの対応

第1〜10回をRust基礎編、第11〜13回をAI協働・MDES実践編とする。全回の`mdes.md`でManifest–Design–Evolve–Sustainをたどる。

- [MDESの進め方](docs/mdes-workflow.md)
- [全体適合性監査](docs/mdes-alignment-audit.md)
