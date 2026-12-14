# 第2回：所有権とムーブ

Author: Tomoyuki Kano

作成日: 2026-12-13 / 120分 / Python・Javaなどの開発経験者向け

学習上の問いは「ある値を、誰が保持し、いつまで使えるのか」。文字列の加工を題材に、スコープ、ムーブ、関数の引数と戻り値、CopyとCloneを学ぶ。

## 読む順序

1. [事前準備](assignments/preparation.md)で第1回を振り返る。
2. [講義本文](materials/textbook.md)と[ハンズオン](materials/hands-on.md)で、予測してから実行する。
3. [授業内演習](exercises/README.md)で文字列加工と所有権の返却を実装する。
4. [理解確認](materials/review-questions.md)と[事後課題](assignments/homework.md)に取り組む。
5. 取り組み後に[解答と設計理由](solutions/README.md)を確認する。

## 配置

- materials/：詳しい本文、PNGの図表、投影原稿、講師用進行、検証記録。
- examples/demo/：動く例を持つ独立したCargoプロジェクト。
- examples/diagnostics/：意図的にコンパイルできない3例。
- exercises/starter/：未実装から始める演習。初期状態は6テスト失敗、事後課題4テスト保留。
- solutions/reference/：授業内・事後課題の完成例と全10テスト。
- assignments/：事前・事後課題、評価、提出テンプレート。
- scripts/：図表の生成と、配布時の初期状態の検証。

ルートに全体workspaceを作らず、動く例と未実装の演習を分けて扱う。外部依存クレートは使わない。各プロジェクトはedition 2024、Cargo.lock付き。

## 最初の実行

講座リポジトリのルートで実行する。

```sh
cargo run --locked --manifest-path lectures/02-ownership-and-moves/examples/demo/Cargo.toml --bin function_flow
```

配布時の検証は次で行う。演習実装後は通常のcargo test等を使う。

```sh
python3 lectures/02-ownership-and-moves/scripts/verify-materials.py
```

講師用：[シラバス](syllabus.md) / [18枚のスライド原稿](materials/slides.md) / [進行ガイド](materials/instructor-guide.md) / [検証記録](materials/validation.md)

[講座全体へ](../../README.md)

## MDESとの接続

[この回のManifest・Design・Evolve・Sustain](mdes.md)と[全体の監査](../../docs/mdes-alignment-audit.md)を参照する。教材の整備と実際の統合・リリースの適合は別に確認する。
