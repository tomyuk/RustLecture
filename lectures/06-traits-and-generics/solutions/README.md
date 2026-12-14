# 第6回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## summarize

RecordのLevelを数えてSummaryにまとめる。出力先やI/O失敗をこの計算へ持ち込まない。

## publish

S: SummarySinkという境界を使い、集計した値をemitへ渡す。戻り値の失敗型はS::Errorで、出力先ごとの型を維持する。

## publish_dyn

dyn SummarySink<Error=io::Error>を受け取り、集計とemitの呼び出しは同じにする。動的な呼び出しで何を固定する必要があるかを読む。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0191の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

汎用の依存性注入基盤や永続化保証は作らない。速度比較は未測定。Infallibleは実行環境の無故障保証ではない。
