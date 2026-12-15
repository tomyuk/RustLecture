# 第6回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## from_records

`Summary::from_records` は記録の列を借りて、レベル別の件数を数える。`match` には `Level` の全バリアントを書き、`_` でまとめない。`from_parsed` は構造体更新記法で `rejected` だけを足す。

## fmt

`Summary` の `Display` は `INFO=1 WARN=0 ERROR=2 rejected=1` の一行。改行は含めず、改行は出力先が足す。`total` は受け付けた行だけの合計。

## emit

`MemorySink::emit` は `*summary` で値を複製して `written` に積み、`Ok(())` を返す（`Error = Infallible`）。`WriterSink::emit` は `writeln!` の結果をそのまま返し、失敗を捨てない。

## publish

`publish<S: SummarySink>` は `sink.emit` を呼ぶだけで、戻り値の失敗の型は `S::Error`。0件の集計も出力する。`publish_dyn` は `&mut dyn SummarySink<Error = io::Error>` を受け取る。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0191の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

汎用の依存性注入基盤や永続化保証は作らない。速度比較は未測定。Infallibleは実行環境の無故障保証ではない。
