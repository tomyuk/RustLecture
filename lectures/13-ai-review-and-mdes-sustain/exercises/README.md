# 第13回 授業内演習

第12回の検証結果を T-RDE の六つの観点と四つの判定にまとめ、新しい要求（JSON に件数を入れたい）に基づいて凍結した契約を ADR-0002 で改訂する。`logsum` の JSON に `fail_on` を加え、作業PRとリリースPRの判断、Sustain の記録を書き、最終成果物を発表する。

## 実装の契約

starter は第12回の完成例に、改訂した契約（`contracts/acceptance.rs.in` と同一の `tests/requirements.rs`）を入れたもの。`gate.rs`・`main.rs`・`cli.rs` と回帰テストは第12回と同じ。変更するのは `src/output.rs` と `src/app.rs`。

### Report と write_json（src/output.rs）

`Report` に `pub fail_on: Option<(Level, usize)>` を足す。`write_json` は `top` の配列を閉じた後、`Some((level, count))` のときだけ `,"fail_on":{"level":"ERROR","count":N}` を書き、最後に `}` と改行を書く。`None` のときの出力は第11回と1バイトも変えない。テキスト出力は変えない。

### report（src/app.rs）

`report` で `Report` を作るとき、`args.fail_on.map(..)` で `(level, count_at_least(&parsed.records, level))` を渡す。件数は終了コードの判定と同じ関数で数え、JSON と終了コードが食い違わないようにする。

## 進め方

1. 第12回の三つの提案を、T-RDE の六つの観点で評価し、四つの判定（Accept・Accept with Follow-up・Request Changes・Reject）のどれかを理由とともに付ける。
2. 本文第5節の ADR-0002 と contracts/frozen.json を読み、第11回の契約との差分を `diff` で確かめる。
3. `cargo test --locked --test requirements` を実行する。初期状態は check 成功、test は5件成功・1件失敗・4件保留（`json_reports_fail_on_only_when_given` が失敗）。
4. `Report` に項目を足し、コンパイルエラーが示す場所（単体テストを含む）をすべて直す。
5. `write_json` と `report` を変更し、改訂した契約を通す。
6. examples/diagnostics/rejected.rs の可否を先に予測し、実行して照合する。
7. 自分の変更の作業PRの説明を、docs/mdes/templates/work-pr.md に沿って書く。

凍結した契約の削除・無効化・書き換えでは完了としない。

## 提出

三つの提案の T-RDE と判定、変更のコード、作業PRの説明、診断の予測と修正、実行結果。事後課題は[詳細](../assignments/homework.md)を参照する。
