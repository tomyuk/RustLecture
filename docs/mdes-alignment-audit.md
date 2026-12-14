# 全13回のMDES適合性監査

Author: Tomoyuki Kano / 監査日: 2026-12-13

結論：教材構成はMDESへ対応する補助教材と検証を追加した。一方、実運用のDefinition of Doneは未充足であり、講座全体や今回の変更を「完全準拠」「統合済み」「Release完了」と認定しない。

## 基準と対象

[添付マニフェストの参照コピー](standards/zyx-mdes-manifest.md)が一次基準。[取得情報とSHA-256](mdes/manifest-source.json)を保存した。MDEを一般的なModel Driven Engineeringへ置き換えず、Manifest–Design–Evolve–Sustainとして評価した。対象は第1〜13回、共通課題、教材作成とGit/CI運用。教育設計上の対応と実行証跡を区別する。

## 全回の確認

| 対象 | 主な学習内容とMDESの接続 | 状態と制約 |
| --- | --- | --- |
| 1 | 固定集計の契約、空入力、Red/Green、振り返り | 既存教材に四相の事後補助文書を追加 |
| 2 | 所有権とMove/Cloneの設計判断 | 同上。作成当時のDesign記録を遡及して証明しない |
| 3 | 借用境界と寿命の契約 | 同上 |
| 4 | 型で表す状態と不正状態 | 同上 |
| 5 | エラー境界と失敗時の出力 | 同上 |
| 6 | traitによる責任分割と差し替え | 同上 |
| 7 | 抽出・集計の契約と処理順 | 同上 |
| 8 | 構成・統合テスト・品質確認 | 同上。ローカル検証とPR承認は別 |
| 9 | 並行処理の共有範囲・異常伝達 | 同上。計測なしに高速化を主張しない |
| 10 | 非同期処理・タイムアウト・総合レビュー | 同上。advisory DB鮮度の確認が残る |
| 11 | Manifest/Design、AI委任、契約、互換性 | 新設。初回Redと改訂履歴を保存 |
| 12 | 独立検証、合成候補、原因特定、CI証跡 | 新設。2不正候補を固定契約で拒否、clone案は別途設計レビュー |
| 13 | 六観点T-RDE、作業/Release PR、Sustain | 新設。ゲートは教育用、実際のPR審査ではない |

各回のREADMEから`mdes.md`へ進める。1〜10回は事後の対応整理であり、全回でTestFirst運用を実施済みとは主張しない。

## 基準別の判定と補完

| マニフェストの要求 | 補完した成果物・証跡 | 判定 |
| --- | --- | --- |
| 四相と螺旋的な反復 | 各回mdes.md、[共通手順](mdes-workflow.md)、第13回の循環図 | 教材対応。授業運用の実測前 |
| 問題・価値・制約・KPI・非目標・見直し条件 | [作業定義](mdes/issues/LOCAL-AI-MDES-001.md)、各回課題 | 具体化。学習KPIは未測定 |
| Roadmap/Milestone/Phase/Epic/Issueの規模別利用 | [Roadmap](mdes/roadmap.md)、Issue様式とローカルID | 草稿。実GitHub Issue未起票 |
| 最新developからIssue別Branch | 試行結果を作業定義に記録 | 未達。.git書き込み拒否、既存docs/rust-course上の草稿 |
| Prototype Firstと本実装の分離 | 第11回本文、Prototype様式、候補の用途明記 | 教材対応。実プロトタイプPRの証拠なし |
| TestFirst、Red/Green/Refactor/Review/T-RDE | Red JSON、固定契約、解答と検証器、ADR | ローカル証跡あり。改訂前Redを改訂後テストの先行証拠にしない |
| 代替案・設計判断・受け入れ条件 | ADR 001/002、contracts、課題、本文 | 文書化。ADRは設計判断の事後記録を含む |
| actによるローカルCI | workflow、fast/full実行器、合成イベント | 設定作成。Dockerソケット拒否で実行未成功 |
| format/lint/test/contract/build/smoke/artifact | ホスト検証スクリプトとevidence JSON | 実測結果は下記参照。act成功には読み替えない |
| security/依存監査 | 自作crateのunsafe禁止、cargo audit、SHA固定checkout | 部分対応。最新advisory更新と実runner検証は残る |
| 六観点T-RDEと判断の強度 | 軽量/完全様式、第13回、[今回の監査](mdes/task-t-rde.md) | Request Changes。未達ゲートを受理済み扱いしない |
| 作業PR→develop、Release PR develop→main | 両PR様式、第13回コード、図 | 運用未実施。レビュー・merge・保護設定未確認 |
| Sustain・ReleaseNotes・既知の制約・次Manifest | [Sustain記録](mdes/sustain-record.md) | 草稿。未公開、学習効果未実測 |
| 任意KBと将来MDES-Orbit | 手順に任意/将来と記載 | 導入済みとはしない |

## 実行記録

- [教材構造・リンク・固定契約](mdes/evidence/artifacts.json)
- [11〜13回の回帰・候補・CLI](mdes/evidence/ai-course.json)
- [ホストfast](mdes/evidence/host-fast.json) / [ホストfull](mdes/evidence/host-full.json)
- [実行環境の制約](mdes/evidence/environment.json)
- [キャッシュを使った依存監査](mdes/evidence/cargo-audit-cached.json)：検出結果とDB鮮度を別々に評価する。

JSONはローカルコマンドの結果で、外部レビューやGitHub上の実在性の証明ではない。今回の適合性判定では未確認を合格に数えない。

## ローカルで確認した結果

全13回と共通プロジェクトのホストfull検証が成功した。追加3回は各35項目、本文の独立例12本、完成例・解答の通常テスト計60件を確認した。候補とCLIの追加チェックは26項目。PNG図表は各回6点、追加計18点。資料構造チェックは191項目で、実運用の適合性を採点するものではない。

actは明示イメージ指定時にホストポートのbind権限で失敗し、docker infoもソケット権限で拒否された。実ジョブは成功していない。

## 次に必要な運用

書き込み可能なGit環境で未コミット変更を保全し、実Issueを分割し、最新develop由来の専用Branchへ作業を整理する。Docker環境でfast/fullのactと更新済み依存監査を成功させ、同じrevisionのT-RDEと作業PRレビューを通してdevelopへ統合する。公開時は別Release PRとSustain記録を更新する。これらを今回の教材作成だけで実施済みにしない。

