# 第4回 授業内演習

`logsum` に `model` module を足す。第3回の借用 `LineView` を所有する `Record` に変換し、処理の進み具合を `RunState` で表す。

## 実装の契約

`src/line.rs` は第3回の完成例と同じ。自分の第3回の解答を使ってもよい。今回の対象は `src/model.rs` で、`Level::label` と型の定義は配布済み、七つの関数が `todo!` になっている。

### from_label

`Level::from_label` は大文字小文字を区別せずに表記を比べ、知らない表記には `None` を返す。比較のために新しい `String` を作らない（`eq_ignore_ascii_case`）。

### from_view

`Record::from_view` は `LineView` のレベルを `Level` に変換し、メッセージだけを `to_string` で複製する。レベルが不明なら `None`。

### accept

`RunState::accept` と `reject` は `self` を値で受け取り、件数を一つ増やした新しい状態を返す。`Pending` からは `Running` になる。`Finished` と `Failed` は変えない。

### finish

`RunState::finish` は `Running` の件数をそのまま `Finished` に移す。`Pending` のまま終えたら0件の完了とする。`fail` は未完了の状態だけを `Failed` にする。

### read_records

`content_lines`・`split_line`・`Record::from_view` を順につなぎ、受け付けた行を `Vec<Record>` に集めながら `RunState` を更新する。最後に `finish` する。

## 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は1件成功・5件失敗・4件保留（成功する1件は `level_order_follows_severity`）。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 設計課題

ジョブに「再試行」を加える。失敗したジョブは最大3回まで再試行でき、3回失敗したら諦める。この仕様を `JobState` の変更として設計する。

- 再試行の回数をどこに持たせるかを決める。`Failed { reason, attempts }` にする、`Retrying { attempt }` を足す、`GaveUp` を足す、などの案を二つ以上比べる。
- 「3回まで」という上限をどこで守るかを決める。状態を作る関数（スマートコンストラクタ）か、遷移を表す関数 `fn retry(state: JobState) -> JobState` か。
- 変更後にコンパイラが示した修正箇所（E0004 の一覧）を記録し、`state_label` と `completed_count` をどう直したかを書く。
- テストを三つ以上追加する。1回目の再試行、3回目の失敗で諦める、完了した状態は再試行できない、を含める。

比べる観点は、矛盾した値（「4回目の再試行中」など）が作れるかどうか、既存の関数の変更量、テストの書きやすさ。

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
