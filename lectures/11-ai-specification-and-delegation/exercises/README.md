# 第11回 授業内演習

総合レビューの改善候補から「CIで ERROR を見落とさない」を選び、`logsum` に `--fail-on LEVEL` を加える。実装の前に Manifest・既存の契約・ADR・受け入れテストを書き、テストを凍結してから、AIへの依頼文と `src/gate.rs` の実装に進む。

## 実装の契約

`src` の他の module は第10回の完成例と同じ。`gate.rs` の `Verdict` と `exit_code`、`judge` の「指定がなければ `Pass`」の部分、`cli.rs` の `--fail-on` の宣言、`app.rs` と `main.rs` の配線は配布済み。凍結した契約は `tests/requirements.rs`（`contracts/acceptance.rs.in` と同一）。

### count_at_least

`records` のうち、レベルが `minimum` 以上のものを数える。比較は `>=`（`Level` は `INFO < WARN < ERROR` の順に `Ord` を持つ）。受け付けた記録だけを数え、`--skip` で読み飛ばした行は対象にしない。

### judge

`fail_on` が `Some(level)` のとき、`parsed.records` に `count_at_least` を当て、1件以上なら `Verdict::Fail { level, count }`、0件なら `Verdict::Pass` を返す。`parsed.rejected` は数えない。

## 進め方

1. 第10回の総合レビューで挙げた改善候補を一つ選び、[本文第3節](../materials/textbook.md)の形で Manifest を書く。題材は `--fail-on` でよい。
2. ADR を書き、終了コード・判定の時期・不正な行の扱いについて代替案を二つ以上比べる。
3. `tests/requirements.rs` を読み、各テストがどの受け入れ条件に対応するかを確かめる。このファイルは凍結されていて、書き換えない。
4. `cargo check --locked` と `cargo test --locked --test requirements` を実行する。初期状態は check 成功、test は3件成功・3件失敗・4件保留。成功している3件は既存の契約を守るテストで、実装が進んだ印ではない。
5. AIへの依頼文を書く（目的・守るもの・判断済みのこと・合格の基準・触ってよい範囲・返してほしいもの）。AIを使わない場合も依頼文は書き、自分で実装する。
6. `src/gate.rs` の二つの関数を実装する。AIの提案を使った場合は、本文第11節の五つの手順を通してから採用する。
7. examples/diagnostics/rejected.rs の可否を先に予測し、実行して照合する。

`gate.rs` の `#![allow(unused)]` は未実装のための抑制で、実装後は外す。凍結した契約の削除・無効化・書き換えでは完了としない。

## 提出

Manifest、ADR、依頼文、実装、テスト結果、診断の予測と修正、採用手順の記録。事後課題は[詳細](../assignments/homework.md)を参照する。
