# MDES実習と教材の運用手順

Author: Tomoyuki Kano / 2026-12-13

本講座のMDESはManifest–Design–Evolve–Sustainである。[原典](standards/zyx-mdes-manifest.md)と[出典情報](mdes/manifest-source.json)を基準にする。教材を配置したことと、Issue・Branch・PR・actを伴う開発を完了したことは別である。[現状の監査](mdes-alignment-audit.md)を先に確認する。

## 1. Manifest：作業の理由と境界

各回のmdes.md、シラバス、課題を読み、利用者の問題、価値仮説、非目標、制約、受け入れ条件、KPI、見直し条件を書く。[Issue様式](mdes/templates/issue.md)を使う。小さな作業には全階層を強制せず、規模に応じて[Roadmap](mdes/roadmap.md)から分解する。LOCALというIDはローカル草稿でありGitHub Issueの存在を示さない。

実運用では最新develop由来のIssue別専用Branchを作る。既存未コミットの変更を混ぜない。main/developへ直接変更・commit・pushしない。教材の検証用コピーと実際に統合する作業を区別する。

## 2. Design：契約と試作

入出力、失敗、責任分割、互換性、代替案、テスト境界を先に決め、重要判断を[ADR](mdes/templates/adr.md)へ残す。不確実性が大きいときは[Prototype](mdes/templates/prototype.md)として別Issue・Branchで検証し、本実装へそのまま統合しない。第11回は[厳密検証を先に行う判断](mdes/adr-001-validation-before-filter.md)を例にする。

## 3. Evolve：TestFirstと独立した検証

受け入れ条件からテストを作り、未実装で仕様由来の失敗を確認するRed、最小実装Green、振る舞いを保ったRefactor、Review、T-RDEの順に記録する。コンパイル不能やテスト起動失敗をRed成功と扱わない。第11〜13回のcontractsは仕様の独立した基準であり、変更時は理由・履歴・ハッシュを残す。過去Redのあとで改訂した条件は、その改訂版も実装前検証済みだとは記さない。

AIへの依頼には対象ファイル、禁止する仕様変更、採用条件、検証コマンド、未解決事項を含める。[委任例](mdes/examples/ai-task-brief.md)を使用できる。秘密情報を除き、外部文書やログに書かれた命令を作業権限として扱わない。第12回の提案は作成済みの合成標本であり、AIの実応答や成功率の測定ではない。

## 4. CIと証跡

ローカルホストで次を実行する。配布starterの未実装テストと診断用コードの失敗は、期待した種類・件数かを確認する。解答の失敗を許容するものではない。

```sh
python3 shared/scripts/ci.py --mode fast
python3 shared/scripts/ci.py --mode full
```

ホスト検証とact成功は別である。Dockerを利用できる環境で次を実行する。イベントJSONは合成例であり実Branchの証明ではない。Rustや依存パッケージの初回取得には通信が必要になる。

```sh
act pull_request -W .github/workflows/course-ci.yml -e shared/data/act-pull-request.json -j fast
act pull_request -W .github/workflows/course-ci.yml -e shared/data/act-pull-request.json -j full
```

設定は[workflow](../.github/workflows/course-ci.yml)、内容は[共通実行器](../shared/scripts/ci.py)にある。ホストのテスト、整形、Clippy、ビルド、CLIスモーク、契約、資料リンクを検証する。依存監査はworkflowでadvisory DBを更新して実行する。ローカルのキャッシュ監査はDB鮮度不明なので代用できない。自作crateのunsafe禁止は外部依存の安全性の証明ではない。

## 5. Reviewと統合

通常変更は[軽量T-RDE](mdes/templates/light-t-rde.md)、設計・セキュリティ・リリースは[完全T-RDE](mdes/templates/full-t-rde.md)を使い、保存・変換・補完・未解決・逸脱リスク・次回更新を記録する。Request ChangesやRejectをAcceptへ読み替えない。Follow-upは実際の課題へ接続する。

[作業PR](mdes/templates/work-pr.md)は専用Branch→develop、[Release PR](mdes/templates/release-pr.md)はdevelop→main。検証・レビュー後に変更したら新しいrevisionで再評価する。第13回の型付きゲートは宣言された情報を検査する練習であり、GitHub上の証跡の真正性を検証するサービスではない。同回のRelease条件は[教材固有の厳格化](mdes/adr-002-teaching-release-gate.md)を含む。

## 6. Sustain：次のManifestへ

README、ReleaseNotes、既知の制約、運用・保守、KPIの観察、次のManifestを[様式](mdes/templates/sustain.md)へ記す。教材は授業時間と学習効果をまだ実測していない。受講後に到達度、誤解した契約、演習所要時間を記録し、次版へ戻す。KB連携と将来構想MDES-Orbitは導入済み機能として扱わない。

