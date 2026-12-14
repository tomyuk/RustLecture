# 第10回 授業内演習

`logsum` に、待ち時間の上限つきの非同期の読み込みを加える。読み込み元を `Fetch` trait で差し替え、`JoinSet` で同時に読み、`timeout` と `select!` で待ちすぎないようにする。テストは Tokio の仮想時刻で動く。

## 実装の契約

`src` の他のmoduleは第9回の完成例と同じ。`fetch.rs` の `Fetch` trait・`FileFetch`・`FakeFetch`・`FetchError`・`Partial`、`--timeout-ms` の経路（`cli.rs`・`app.rs`）は配布済み。自分の第9回の解答を使ってもよい。対象は `src/fetch.rs` の三つの関数で、`Cargo.toml` には `tokio = "=1.54.1"` が加わっている。

### fetch_one

`timeout(limit, fetcher.fetch(&name))` を `.await` し、三つの結果を `FetchError` の `Io`・`TimedOut`・`Parse` に分ける。`timeout` にはまだ `.await` していない Future を渡す。どの失敗にも `name` を残す。

### fetch_all

`fetcher` を `Arc` で包み、各名前について `JoinSet::spawn` で `(index, fetch_one(..))` を返すタスクを先にすべて起動する。`join_all` の結果を `index` で入力の順に並べ直す。順に `.await` しない。

### fetch_until

全体の締め切り `Instant::now() + deadline` を一度だけ計算し、`select!` で `set.join_next()` と `sleep_until(until)` を競わせる。締め切りが先なら `set` を `drop` して残りを中止する。`done` と `pending` はどちらも入力の順にする。

## 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
