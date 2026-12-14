# 第5回 授業内演習

`logsum` に `error` と `parse` module を足す。読めない行の理由を型で返し、不正な行で止めるか記録して続けるかを `Policy` で選べるようにする。ライブラリのエラー型は `thiserror` で定義し、CLIの `main` は `anyhow` で文脈を足す。

## 実装の契約

`src/line.rs` と `src/model.rs` は第4回の完成例と同じ。自分の第4回の解答を使う場合は、今回の `Cargo.toml`（`anyhow` と `thiserror` の依存）と `Cargo.lock` もコピーする。`src/error.rs` のエラー型と `src/main.rs` は配布済みで、対象は `src/parse.rs` の三つの関数。

### parse_line

split_onceで最初の | だけを分け、左右を trim する。区切りがなければ `MissingSeparator`、どちらかが空なら `EmptyField`、レベルが不明なら `UnknownLevel(表記)` を、渡された行番号と一緒に `ParseError` で返す。

### parse_text

lines と enumerate で行番号（1始まり、空行と `#` 行も数える）を付け、空行と `#` 行は読み飛ばす。`(parse_line の結果, policy)` の組で `match` し、`Stop` なら最初の `Err` を返し、`Skip` なら `Parsed::rejected` に集めて続ける。

### load

fs::read_to_string の失敗は `map_err` で `LoadError::Io { path, source }` にしてファイル名を残す。解析の失敗は `?` が `#[from]` の `From` で `LoadError::Parse` に変換する。

## 進め方

1. starter/src の今回のmoduleと、前回までに作ったmoduleを読む。
2. cargo check --lockedとcargo test --lockedを実行する。初期状態はcheck成功。`tests/requirements.rs` は0件成功・6件失敗・4件保留。前回までの回帰テスト（`tests/lessonNN.rs`）はすべて成功する。未実装のtodo!による失敗は、配布時に意図した状態です。
3. [テストの対応表](../materials/textbook.md)を読み、最初の授業内ケースから実装する。
4. 本文と同じ名前で、値や失敗の受け渡しを図にする。
5. examples/diagnostics/ の4つの診断例について、エラー番号と行を先に予測し、実行後に照合する。
6. 独自の境界ケースを一つ考え、検出する誤りを書く。

スターターの未使用変数・配布済み未使用部品への限定的なallow属性は未実装のためのもの。実装後は不要な抑制を外し、警告を確認する。テストの削除・無効化では完了としない。

## 設計課題

不正な行で止めずに、正しい行を使いながら不正な行をすべて報告する関数 `parse_all` を設計する。シグネチャも自分で決める。

- 戻り値の型を次の三つから選び、選んだ理由と選ばなかった理由を書く。
  1. `(Vec<Record>, Vec<ParseError>)`
  2. `Result<Vec<Record>, Vec<ParseError>>`（一つでも不正なら `Err` だが、不正な行はすべて報告する）
  3. 独自の構造体（例：`struct Parsed { records: Vec<Record>, errors: Vec<ParseError> }`）
- 不正な行が千行あったときの扱いを決める。全部報告するか、上限を設けるか。
- `parse_line` を再利用し、テストを三つ以上書く。全行正しい、全行不正、混在の三つは必ず含める。

比べる観点は、呼び出し側が「使ってよい結果か」を判断しやすいか、`?` と組み合わせやすいか、テストが書きやすいか。

## 提出

実装、テスト、診断の予測と修正版、値や失敗を追う図、設計理由、実行結果。事後課題の対象は[詳細](../assignments/homework.md)を参照する。
