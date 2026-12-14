# 共通演習と最終課題の作業起点

Author: Tomoyuki Kano

各回のコードは、その回だけで検証できる独立したスナップショットとして保持する。借用、型、エラー、出力の抽象化、抽出、CLI、並行・非同期という学習順で、同じログの題材を段階的に扱う。

log-summary/は第8回の完成例を基にした、動作する最終課題の作業起点。解析・集計・入出力のモジュール、CLI、10件の統合テストと1件のドキュメントテストを持つ。第9回の並行処理や第10回の非同期演習をすべて統合した最終解答ではない。

```sh
cargo run --locked --manifest-path project/log-summary/Cargo.toml -- shared/data/sample.log
cargo test --locked --manifest-path project/log-summary/Cargo.toml
```

標準出力はINFO=2 WARN=1 ERROR=1。パスは一つ、正常終了0、入力・出力の失敗1、引数の数の不正2。失敗はstderrへ出す。固定レベル、UTF-8全体読取、最初の不正行で停止という制約がある。

受講者はここから抽出条件、出力先、必要なら複数ファイル処理を足す。第6回と第9回の契約をどう保存したかを説明する。非同期化は必須ではない。

[最終課題の評価](../docs/assessment.md) / [第8回](../lectures/08-project-structure-and-quality/README.md) / [第9回](../lectures/09-concurrency/README.md) / [第10回](../lectures/10-async-and-final-review/README.md)

## AI協働編への接続

第11〜13回ではこのCLIの契約を基準に、レベル抽出、独立した検証、T-RDEとSustainを学ぶ。コードは各回の独立crateにあり、この作業起点へ自動統合した状態ではない。[MDES実施手順](../docs/mdes-workflow.md)と[監査](../docs/mdes-alignment-audit.md)を参照する。
