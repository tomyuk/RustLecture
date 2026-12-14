# 第7回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## at_least

`records.iter().filter(...)` をそのまま返す。`Vec` に集めない。クロージャには `move` で `minimum` を持たせる。比較は `>=` で、境界の重要度を含める。

## count_by

`entry(key(record)).or_insert(0)` で一回の検索で数える。キー関数は `Fn` で受け取り、外の状態を書き換えない。シグネチャの `'a` は変えない。

## top_messages

`count_by` でメッセージごとに数え、`(&str, usize)` の `Vec` にしてから、件数の降順・同数ならメッセージの昇順で並べ、`truncate(n)` する。

## redact

`iter_mut` で一件ずつ借り、`word` を含むメッセージだけを `replace` で書き換える。書き換えた件数を返す。空の `word` では何もしない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0382の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

性能の優劣は未測定。例のredactは情報漏えいを網羅的に防ぐ匿名化ではなく、条件付き書き換えの練習。
