# 第6回 授業内演習

`logsum` に `summary` と `sink` module を足す。件数の集計を入出力から切り離し、出力先を `SummarySink` trait で差し替えられるようにする。テストではメモリに、CLIでは標準出力に、同じ `publish` を通して書く。

## 実装の契約

`src/line.rs`・`model.rs`・`error.rs`・`parse.rs` は第5回の完成例と同じ。自分の第5回の解答を使ってもよい。`src/summary.rs` と `src/sink.rs` は型と trait の定義だけが配布済みで、関数とメソッドの本体が `todo!` になっている。

### from_records

`Summary::from_records` は記録の列を借りて、レベル別の件数を数える。`match` には `Level` の全バリアントを書き、`_` でまとめない。`from_parsed` は構造体更新記法で `rejected` だけを足す。

### fmt

`Summary` の `Display` は `INFO=1 WARN=0 ERROR=2 rejected=1` の一行。改行は含めず、改行は出力先が足す。`total` は受け付けた行だけの合計。

### emit

`MemorySink::emit` は `*summary` で値を複製して `written` に積み、`Ok(())` を返す（`Error = Infallible`）。`WriterSink::emit` は `writeln!` の結果をそのまま返し、失敗を捨てない。

### publish

`publish<S: SummarySink>` は `sink.emit` を呼ぶだけで、戻り値の失敗の型は `S::Error`。0件の集計も出力する。`publish_dyn` は `&mut dyn SummarySink<Error = io::Error>` を受け取る。

## 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の5つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 設計課題

出力側の `SummarySink` と対になる、入力側の trait `RecordSource` を設計する。シグネチャも自分で決める。

- 実装を二つ書く。`Vec<String>` から行を返すものと、`BufRead` を包んでファイルや標準入力から行を返すもの。
- 次の三点について、選んだ形と理由を書く。
  1. 失敗の表し方。関連型 `type Error` にするか、`io::Error` に固定するか。
  2. 行の返し方。`fn next_line(&mut self) -> Option<Result<String, Self::Error>>` のように一行ずつ返すか、`Iterator` を返すメソッドにするか。
  3. `dyn RecordSource` として使えるようにするか。使えるようにするなら、dyn 互換性のためにどのメソッドの形を変えたか。
- 二つの実装それぞれにテストを一つ以上書く。`BufRead` 版は `std::io::Cursor` を使えばファイルなしでテストできる。

正解は一つではない。比べる観点は、テストの書きやすさ、失敗の情報がどこまで残るか、利用者が三つ目の実装を足すときに何を書く必要があるか。

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
