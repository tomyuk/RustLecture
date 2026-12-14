# 第7回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## select

iterで共有参照を取り、minimum以上を残してVec<&Record>へ集める。元のRecordは複製せず、入力が保持する内容を借りる。

## count_loop

HashMapのentryで初期値0を作り、各レベルを1ずつ増やす。存在しないキーを添字で決め付けない。

## count_iter

foldの初期状態を空のHashMapとし、各反復で更新したmapを返す。loop版と意味を合わせる。

## redact

iter_mutで要素への可変参照を得る。Vecの長さを変えず、Errorのmessageだけ置き換える。

## into_messages

into_iterでRecordを所有値として取り出す。r.messageをムーブしてVec<String>に集める。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0382の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

性能の優劣は未測定。例のredactは情報漏えいを網羅的に防ぐ匿名化ではなく、条件付き書き換えの練習。
