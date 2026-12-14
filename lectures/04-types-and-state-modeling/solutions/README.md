# 第4回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## state_label

参照で状態を読み、全状態をmatchする。文字列リテラルを返すので所有するStringを作らない。

## completed_count

DoneのcountだけSomeで返す。0も正常な完了件数なのでNoneへ置き換えない。

## finish

引数レコード列の長さをDoneのデータにする。Pending等のフラグと件数を別に持たない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0004の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

公開フィールドの入力妥当性や、状態間の遷移規則までは強制していない。型状態パターンは発展内容。
