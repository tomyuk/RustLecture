# 第12回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## parse_args

第11回と同じ引数の契約を維持する。候補の評価のために、既存の利用方法を削らない。

## summarize_filtered

全行のparse_textが成功した後で抽出する。panicでResultを置き換えず、不正な行と元の行番号を保持して呼び出し元へ返す。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0599の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

候補は合成例。実AIの精度・独立性・生産性を測定していない。ハッシュ照合は署名ではなく、CIや権限の実行証明にもならない。
