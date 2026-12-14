# 第10回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## fetch_one

`timeout(limit, fetcher.fetch(&name))` を `.await` し、三つの結果を `FetchError` の `Io`・`TimedOut`・`Parse` に分ける。`timeout` にはまだ `.await` していない Future を渡す。どの失敗にも `name` を残す。

## fetch_all

`fetcher` を `Arc` で包み、各名前について `JoinSet::spawn` で `(index, fetch_one(..))` を返すタスクを先にすべて起動する。`join_all` の結果を `index` で入力の順に並べ直す。順に `.await` しない。

## fetch_until

全体の締め切り `Instant::now() + deadline` を一度だけ計算し、`select!` で `set.join_next()` と `sleep_until(until)` を競わせる。締め切りが先なら `set` を `drop` して残りを中止する。`done` と `pending` はどちらも入力の順にする。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0308の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

ネットワークの実通信、実時間の速度測定、強制的なCPU停止は確認していない。非同期化は最終成果物の必須条件ではない。
