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

`logsum` の出力に、形式と出力先の選択を加える。集計（`Summary`）は変えずに、`SummarySink` の実装を足すことで対応する。

### 要求

- `logsum PATH [--skip] [--format text|kv] [--out FILE]` の形で受け取る。`PATH` の後のオプションは順不同。
- `--format text`（既定）は今と同じ一行（`INFO=1 WARN=0 ERROR=2 rejected=1`）。`--format kv` は `info=1`・`warn=0`・`error=2`・`rejected=1` の四行。
- `--out FILE` を付けると、標準出力に書くのと同じ内容を `FILE` にも書く（既存なら上書き）。標準出力への出力はなくさない。
- `FILE` を作れない（ディレクトリがないなど）ときは、入力を読む前に失敗にする。終了コード1、標準エラーに `FILE` を含む理由、標準出力には何も書かない。
- 使い方の誤り（`PATH` がない、知らない形式、`--out` に値がない）は終了コード2で、標準出力には何も書かない。

形式ごとに `SummarySink` の実装を作るか、一つの実装に形式を持たせるか、二つの出力先へ書くのを新しい型（たとえば二つの出力先を持つ型）で表すか、出力先を `dyn SummarySink` で選ぶかジェネリクスで選ぶかは自分で決める。

### 受け入れ条件

[design/acceptance.rs](design/acceptance.rs) を starter の `tests/design.rs` にコピーし、5件すべてが成功すること。このテストは一時ディレクトリに入力を作り、バイナリを起動して、標準出力・標準エラー・終了コードと、`--out` で書かれたファイルの中身だけを確かめる。

```sh
cd lectures/06-traits-and-generics/exercises/starter
cp ../design/acceptance.rs tests/design.rs
cargo test --locked --test design
```

| テスト | 確かめる振る舞い |
| --- | --- |
| `text_is_the_default` | `--format` なしは今と同じ一行（既存の振る舞いを壊していないことの確認） |
| `kv_format` | `--format kv` で四行 |
| `out_writes_the_same_to_file` | 標準出力とファイルに同じ内容。オプションは順不同 |
| `unwritable_out_fails_before_reading` | 作れない出力先は終了コード1、標準出力は空 |
| `usage_errors_exit_2` | 引数なし・知らない形式・値のない `--out` は終了コード2 |

加えて、自分で作った `SummarySink` の実装それぞれに、`Vec<u8>` へ書かせて中身を確かめる単体テストを書く。二つの出力先へ書く型を作った場合は、片方が失敗したときの振る舞いを確かめるテストも書く（失敗する `Write` を自作すればよい）。

### 提出物

- 実装と、受け入れテスト5件・自作テストの実行結果。
- 設計メモ（A4一枚程度）：出力先の選び方を二案以上比べ、選んだ理由。比べる観点は、三つ目の形式（たとえば CSV）を足すときに書く量、`dyn` にしたときに関連型 `Error` をどう固定したか、片方の出力先が失敗したときにもう片方へ書いた内容をどう扱うか。

### 評価の観点

| 観点 | 配点 | 基準 |
| --- | --- | --- |
| 受け入れ条件 | 30% | 5件すべて成功。一部のみなら件数に比例 |
| 抽象化の設計 | 30% | 形式・出力先の追加が既存の実装の変更なしにできる、またはできない理由を説明している |
| テスト | 20% | 各実装の単体テストがあり、失敗する出力先のテストがある |
| 比較と説明 | 20% | 二つ以上の案を観点を挙げて比べている。孤児規則（E0117）などでつまずいた点があれば記録している |

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
