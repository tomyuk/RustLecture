# 第12回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例は reference/src/gate.rs、回帰テストは reference/tests/regressions.rs。

## 三つの提案の採否

| 提案 | 契約の結果 | 判断 | 理由 |
| --- | --- | --- | --- |
| exit-early | 7件成功・3件失敗 | 不採用 | `process::exit(3)` が出力より先に走り、レポートが消える。ADR-0001 の「出力の後に判定」を覆す |
| count-rejected | 9件成功・1件失敗 | 不採用 | 読み飛ばした行を数え、ADR-0001 の決定を書き換える。要求の変更として扱うなら新しい Manifest が要る |
| extra-clone | 10件成功 | 修正を求めて再提出 | `to_vec` の複製は何も守っていない（`&[Record]` で書き換えはできない）。行を消せば採用できる |

`--include-ignored` を付けないと、count-rejected は授業内の6件をすべて通す。

## count_at_least

```rust
records.iter().filter(|record| record.level >= minimum).count()
```

## judge

```rust
let Some(level) = fail_on else { return Verdict::Pass; };
match count_at_least(&parsed.records, level) {
    0 => Verdict::Pass,
    count => Verdict::Fail { level, count },
}
```

単体テスト `counts_the_given_level` は、名前と期待値を要求に合わせる（完成例では `higher_levels_count`。WARN 以上で `count: 2`）。

## 回帰テスト

`error_counts_toward_warn_threshold`（ERROR 一件を WARN 以上として数える）と `rejected_line_is_not_an_error`（不正な行一行だけの入力で `Pass`）。どちらも反例を縮めた結果で、凍結した契約とは別のファイルに置く。

## 診断

E0599：`Result<Vec<u32>, ()>` に `len` はない。`parse()?.len()`（呼び出し側も `Result` を返す）か、`match` で `Err` を扱ってから `len` を呼ぶ。

E0382（moved_by_dbg.rs）：`dbg!(records)` で所有権が移る。`dbg!(&records)` と参照を渡す。観察が終わったら行ごと消す。

E0369（missing_partial_ord.rs）：`Level` が `PartialOrd` を実装していない。`#[derive(PartialEq, PartialOrd)]` にすると宣言順で比べられる。

## 制約

実AIの出力のばらつきは扱っていない。三つの提案は教材のために用意した差分で、実際のAIの提案の分布を代表するものではない。Windows での終了コードの扱いと、GitHub Actions 以外の CI での表示は未検証。
