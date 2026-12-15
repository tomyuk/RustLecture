# 第12回：AI生成コードの検証とデバッグ：MDESでの扱い

Author: Tomoyuki Kano

状態：教材への教育的な接続。第1〜10回の記録は既存成果からの事後整理で、実装前に四相が実施された証拠ではない。実GitHub運用の完了も意味しない。

## Manifest

問題：AIから受け取った `--fail-on` の提案3件と実装を、説明に頼らずに採否判断したい。学習上の問いは「生成物の説明に頼らず、何を根拠に正しさを判断するか」。

利用者：AIの提案をレビューする開発者。価値仮説：凍結した契約・反例・差分の読解で、採否と理由を再現できる形で示せる。

受け入れ条件：凍結した契約（第11回と同じ10件）を `--include-ignored` で全件満たす。見つけた不具合ごとに最小の反例を回帰テストとして別のファイルに置く。提案3件の採否を、版・コマンド・結果とともに報告する。

非目標：契約の改訂（第13回）、デバッガやプロパティベーステストの道具、性能の測定、実AIの出力の評価。学習KPIは契約と検証の対応の説明、未確認範囲の明示。実受講者の達成率は測定前。

見直し条件：型の都合で元の要求を弱めた場合、期待値が仕様から離れた場合、説明できない変更が増えた場合はDesignまたはManifestへ戻る。

## Design

[シラバス](syllabus.md)、[本文](materials/textbook.md)、[設計差分](materials/design-note.md)を読む。変更する入力・出力、所有・借用、失敗の経路を図へ対応させる。

設計判断は[ADRテンプレート](../../docs/mdes/templates/adr.md)で、採用案だけでなく却下案と帰結を記す。未知性がある場合だけ、小さなPrototypeを別の場所で行い、結果をDesignへ戻す。本体へ無審査で統合しない。

## Evolve / Test Spec

完成例の判定は[solutions/reference/src/gate.rs](solutions/reference/src/gate.rs)、回帰テストは[regressions.rs](solutions/reference/tests/regressions.rs)。要求を検査するテストは[テストコード](solutions/reference/tests/requirements.rs)。初期スターターの期待された失敗は[検証記録](materials/validation.md)を参照する。

実装前の期待、Red、Green、Refactor、Review、T-RDEを分ける。既存のテストがあることを、過去にTest Firstが行われた証明とはしない。今回の学習では実際に実行した順序と対象を自分の提出メモへ残す。

コード変更のIssueと専用Branch、develop宛PRは[共通手順](../../docs/mdes-workflow.md)に従う。最初の基礎演習はローカル草稿で練習できるが、それを実運用の必須手順の免除とは呼ばない。

## Sustain / 軽量T-RDE

1. 保存：元の入力・出力・失敗の意味のうち保ったもの。
2. 変換：構造や表現を変えたものと、互換性の影響。
3. 補完：追加した説明、反例、検証。
4. 未解決：未確認の環境、性能、学習上の疑問。
5. 逸脱リスク：コンパイル都合、テスト都合で要求を変えていないか。
6. 次回更新：次の回またはFollow-upで検証する具体的な問い。

作業統合とリリースは別に判断する。全講座の最終成果物で完全T-RDEとRelease/Sustainを演習する。Issue、PR、act、リリースが未実施なら、その状態を残す。

## 原標準と適用範囲

[MDES参照コピー](../../docs/standards/zyx-mdes-manifest.md)の3、9、13〜20、24〜25章を基準にする。[全体監査](../../docs/mdes-alignment-audit.md)は資料の有無と実行した運用を区別する。
