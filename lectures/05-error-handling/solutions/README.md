# 第5回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## parse_line

split_onceで形式を分け、列挙したレベル以外を拒否し、空メッセージを拒否する。入力の行番号をエラーへ残す。

## parse_text

linesの各行へ1始まりの番号を付け、Resultのcollectで最初のErrを返す。空ファイルでは行がないので成功する。

## load_records

read_to_stringのI/O失敗とparse_textの解析失敗を?で伝播し、FromでLoadErrorへ包む。失敗を空のVecに変換しない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0277の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

入力を全体読み込みする。巨大ファイル、複数エラーをまとめる継続方式、他OSの権限差は未検証。
