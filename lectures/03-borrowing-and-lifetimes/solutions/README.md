# 第3回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## split_record

split_onceで最初の | だけを分け、両側の空を調べる。戻す二つは入力の一部への参照で、to_ownedやcloneで複製しない。INFOかどうかの妥当性検証は第5回へ残す。

## mark_in_place

&mut Stringを受け取ることで呼び出し元が所有し続ける文字列へ追加する。push_strは長さを変えるので、&mut strへの置換は適切ではない。

## longer

二つの引数と戻り値に同じ寿命パラメータを書く。選ぶ条件はlenの大小であり、参照元の値を関数内で新しく作らない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0502の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

複雑な寿命境界、高階ライフタイム、自己参照構造は扱わない。longerはバイト長の比較で、人に見える文字数の比較ではない。
