# 第12回 授業内演習

第11回で凍結した `--fail-on` の契約を変えずに、AIから受け取った三つの提案（差分）と、不具合を含む `gate.rs` を検証する。契約を `--include-ignored` まで含めて実行し、失敗を読み、反例を小さくして原因を直し、回帰テストを別のファイルに置く。

## 実装の契約

starter は第11回の完成例に、AIが書いた `gate.rs` を入れたもの。`main.rs`・`app.rs`・`cli.rs` と凍結した契約 `tests/requirements.rs`（第11回と同じ sha256）は変えない。直す場所は `src/gate.rs` だけで、回帰テストは `tests/regressions.rs` に新しく書く。

### count_at_least

`==` で比べているため、`--fail-on warn` で ERROR を数えない。`>=` に直す。付いてきた単体テスト `counts_the_given_level` は同じ誤解で期待値を書いているので、要求（WARN 以上で2件）に合わせて直す。

### judge

`parsed.rejected.len()` を件数に足しているため、`--skip` で読み飛ばした行が判定に入る。ADR-0001 のとおり、受け付けた記録だけを数える。この不具合は `--include-ignored` を付けたときに `skipped_lines_never_count` で見つかる。

## 進め方

1. 三つの提案を、第11回の starter の別々の複製に当てる（`patch -p1`）。複製ごとに `target` を消し、凍結した契約を `cargo test --locked --test requirements -- --include-ignored` で実行する。
2. 提案ごとに、失敗したテストと採否の理由を一文で書く。全件通る提案も、差分を一行ずつ読んで判断する。
3. この回の starter で `cargo test --locked --test requirements` を実行する。初期状態は check 成功、test は5件成功・1件失敗・4件保留。
4. 失敗の出力（テスト名・行・値）から推測を一つ立て、確かめる最小の入力を作る。
5. `gate.rs` の不具合を一つずつ直し、そのたびに契約を実行する。単体テストの誤った期待値も直す。
6. 最小の反例を `tests/regressions.rs` に回帰テストとして置く。
7. examples/diagnostics/rejected.rs の可否を先に予測し、実行して照合する。

凍結した契約の削除・無効化・書き換えでは完了としない。

## 提出

提案ごとの採否と理由、`gate.rs` の修正、回帰テスト、診断の予測と修正、実行結果の報告（版・環境・コマンド・件数・確かめていないこと）。事後課題は[詳細](../assignments/homework.md)を参照する。
