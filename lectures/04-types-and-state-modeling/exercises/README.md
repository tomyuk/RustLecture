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

`logsum` に二つの要求が加わった。一つは `DEBUG` レベルを受け付けること、もう一つは不正な行が多すぎる入力を途中で打ち切ることである。この変更を、`Level` と `RunState` の型の変更として設計する。

### 要求

- 引数なしで起動したら、標準入力からログを読む（今の固定の `SAMPLE` の代わり）。
- `DEBUG` を新しいレベルとして受け付ける。重要度は `DEBUG < INFO < WARN < ERROR` の順。表記の大文字小文字は区別しない。
- 受け付けた行は、今と同じく `LEVEL: message` の形で一行ずつ標準出力に書く。
- 不正な行（区切りがない、レベルが不明）は3行までは読み飛ばして続ける。4行目の不正な行に出会ったら、その時点で読み込みを打ち切る。コメント行と空行は不正な行に数えない。
- 最後の行に状態を書く。正常に終わったら `状態: 完了（受理N件・拒否M件）`、打ち切ったら `状態: 中断（K行目で拒否が3件を超えました）`。`K` は入力の物理行の番号（1始まり、コメントと空行も数える）。
- 終了コードは、完了なら0、中断なら1。

打ち切りを `RunState` のどの variant で表すか（`Failed` を使うか、新しい variant を足すか）、上限の「3」をどこに持たせるか（定数、`RunState` のフィールド、遷移の関数の引数）、行番号をどこで数えるかは自分で決める。

### 受け入れ条件

[design/acceptance.rs](design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストはバイナリを起動して標準入力にログを渡し、標準出力と終了コードだけを確かめる。

```sh
cd lectures/04-types-and-state-modeling/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

| テスト | 確かめる振る舞い |
| --- | --- |
| `debug_level_is_accepted` | `DEBUG` の行を受け付け、完了の行に件数が出る |
| `level_label_ignores_case` | `debug`・`Warn` のような表記も受け付ける |
| `up_to_three_rejections_still_finish` | 不正な行3行までは完了。コメントと空行は数えない |
| `fourth_rejection_aborts` | 4行目の不正な行で中断し、それより後を読まない。終了コード1 |
| `empty_input_finishes_with_zero` | 空の入力は0件で完了 |

`DEBUG` を受け付けると、配布済みの `requirements.rs` のうち `DEBUG` を不明なレベルとして扱っていたテストが失敗する。要求が変わったのでテストも直す。どのテストをどう直したか、なぜ直してよいと判断したかを設計メモに書く。

加えて、自分で決めた型と関数に対する単体テストを三つ以上書く。そのうち一つは、中断した後の状態に `accept` や `reject` を呼んでも状態が変わらないことを確かめるものにする。

### 提出物

- 実装と、受け入れテスト5件・直した既存テスト・自作テストの実行結果。
- 設計メモ（A4一枚程度）：打ち切りの表し方を二案以上比べ、選んだ理由。`DEBUG` を足したときにコンパイラが示した修正箇所（E0004 の一覧）と、その直し方。

### 評価の観点

| 観点 | 配点 | 基準 |
| --- | --- | --- |
| 受け入れ条件 | 30% | 5件すべて成功。一部のみなら件数に比例 |
| 型の設計 | 30% | 矛盾した値（「中断したのに件数が増える」など）が作れない、または作れない理由を説明している |
| テスト | 20% | 中断後の遷移を確かめる単体テストがあり、既存テストの修正理由が書かれている |
| 比較と説明 | 20% | 二つ以上の案を、作れる値・既存関数の変更量・テストの書きやすさで比べている |

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
