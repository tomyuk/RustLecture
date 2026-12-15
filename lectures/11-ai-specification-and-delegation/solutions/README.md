# 第11回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例は reference/src/、凍結した契約は reference/tests/requirements.rs（`contracts/acceptance.rs.in` と同一）。

## count_at_least

```rust
records.iter().filter(|record| record.level >= minimum).count()
```

`>=` にする理由は、`--fail-on warn` が「WARN 以上」を意味するからです。`==` にすると `higher_levels_also_count` が失敗します。引数を `&[Record]` にしたのは、`Vec` を受け取らずに済み、呼び出し側が所有権を手放さなくてよいからです。

## judge

```rust
let Some(level) = fail_on else { return Verdict::Pass; };
match count_at_least(&parsed.records, level) {
    0 => Verdict::Pass,
    count => Verdict::Fail { level, count },
}
```

`parsed.rejected` を数えない理由は ADR-0001 にあります。読み飛ばした行はレベルが確定していないので、ERROR として数えると「壊れた行が多いほど失敗しやすい」という別の基準が混ざります。壊れた行で止めたいなら、既定の `--stop`（終了コード1）を使います。

完成例の `gate.rs` には単体テストが3件あります。これは完成例の内部設計を守るテストで、契約ではありません。

## 解答の検証

reference で `cargo test --locked -- --include-ignored` を実行し、凍結した契約10件を含む全件が成功することを確かめる。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断 E0004 の修正では、`Verdict::Fail { .. } => 3` の腕を足す。`_ => 3` でもコンパイルは通るが、`Verdict` に variant を足したときに検出されなくなる。

診断 E0308（exit_code_type.rs）の修正では、`return 3;` を `return ExitCode::from(3);` にする。数値3の意味は型が表さないので、ADR-0001 と受け入れテストで固定する。

診断 E0425（renamed_api.rs）の修正では、実装の関数名を契約の `count_at_least` に戻す。テストの呼び出しを新しい名前へ書き換えるのは、凍結契約の変更にあたる。

## 制約

実AIの精度、生産性、モデル間比較は測定していない。終了コード3を CI がどう表示するかは、GitHub Actions 以外では確かめていない。Windows の終了コードの扱いは未検証。
