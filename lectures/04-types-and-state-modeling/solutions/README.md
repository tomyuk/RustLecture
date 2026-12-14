# 第4回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## from_label

`Level::from_label` は大文字小文字を区別せずに表記を比べ、知らない表記には `None` を返す。比較のために新しい `String` を作らない（`eq_ignore_ascii_case`）。

## from_view

`Record::from_view` は `LineView` のレベルを `Level` に変換し、メッセージだけを `to_string` で複製する。レベルが不明なら `None`。

## accept

`RunState::accept` と `reject` は `self` を値で受け取り、件数を一つ増やした新しい状態を返す。`Pending` からは `Running` になる。`Finished` と `Failed` は変えない。

## finish

`RunState::finish` は `Running` の件数をそのまま `Finished` に移す。`Pending` のまま終えたら0件の完了とする。`fail` は未完了の状態だけを `Failed` にする。

## read_records

`content_lines`・`split_line`・`Record::from_view` を順につなぎ、受け付けた行を `Vec<Record>` に集めながら `RunState` を更新する。最後に `finish` する。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0004の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

公開フィールドの入力妥当性や、状態間の遷移規則までは強制していない。型状態パターンは発展内容。
