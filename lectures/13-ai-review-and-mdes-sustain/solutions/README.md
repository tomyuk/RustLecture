# 第13回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例は reference/src/output.rs と reference/src/app.rs。

## 三つの提案の判定

| 提案 | 判定 | 理由 |
| --- | --- | --- |
| exit-early | Reject | 出力の前に終了し、レポートを保つ要求と ADR-0001 の判定の位置を覆す。行を消すと提案として残るものがない |
| count-rejected | Reject | 読み飛ばした行を数えないという決定の書き換え。考え方を活かすなら新しい Manifest |
| extra-clone | Request Changes | 契約はすべて満たす。理由のない `to_vec` を消せば Accept |

## Report と write_json

```rust
write!(out, "]")?;
if let Some((level, count)) = report.fail_on {
    write!(out, r#","fail_on":{{"level":"{}","count":{count}}}"#, level.label())?;
}
writeln!(out, "}}")
```

`null` を書かずに項目ごと省くのは、`--fail-on` を指定しない利用者の出力を1バイトも変えないため（ADR-0002）。

## report

```rust
fail_on: args.fail_on.map(|arg| {
    let level = Level::from(arg);
    (level, count_at_least(&parsed.records, level))
}),
```

判定と同じ `count_at_least` を使い、JSON の件数と終了コードの判定が食い違わないようにする。

## 診断

E0004：`Check::Failed` と `Check::NotRun` を扱っていない。両方の腕を足して `false` を返す。`_ => false` でもコンパイルは通るが、検査の種類を足したときに検出されない。

E0063（missing_field.rs）：`Report` に足した `fail_on` を既存の生成箇所が書いていない。`fail_on: None` を足す。この診断の一覧が、改訂の波及先になる。

E0308（optional_field.rs）：`Option` をタプルとして分解している。`if let Some((level, count)) = report.fail_on` と書き、`None` のときは項目を出さない。

## 制約

実際の GitHub 上での PR・ブランチ保護・リリースは演習の必須にしていない。未知の項目を拒む JSON の読み手（Jackson の既定設定など）は、`--fail-on` 指定時に影響を受ける。Windows での終了コードの扱いは未検証。
