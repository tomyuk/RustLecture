# 第13回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-14

## 0. 場所と前提を確認する

```sh
cd lectures/13-ai-review-and-mdes-sustain
pwd
rustc --version
cargo --version
```

## 1. まず結果を予測する

第12回の検証結果を T-RDE の六つの観点と四つの判定にまとめ、新しい要求（JSON に件数を入れたい）に基づいて凍結した契約を ADR-0002 で改訂する。`logsum` の JSON に `fail_on` を加え、作業PRとリリースPRの判断、Sustain の記録を書き、最終成果物を発表する。

`--format json --fail-on error` で sample.log を集計したとき、JSON の末尾がどうなるかを予測する。`--fail-on` を外した場合も予測する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --format json --fail-on error
echo "status=$?"
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --format json
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin json_compat
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
{"files":1,"info":2,"warn":1,"error":1,"rejected":0,"top":[{"message":"再試行","count":1},{"message":"接続失敗","count":1}],"fail_on":{"level":"ERROR","count":1}}
```

`status=3` になる。`--fail-on` を外すと、`fail_on` の項目がない JSON で `status=0` になる。

## 3. 契約の改訂を確かめる

```sh
diff ../11-ai-specification-and-delegation/contracts/acceptance.rs.in contracts/acceptance.rs.in
sha256sum ../11-ai-specification-and-delegation/contracts/acceptance.rs.in contracts/acceptance.rs.in
cat contracts/frozen.json
```

`previous_sha256` が第11回の sha256 と一致することを確かめる。

## 4. コンパイル診断を予測してから見る

examples/diagnostics/ の三つの診断例を開き、可否と理由を書いてから実行する。意図的に失敗するコマンドである。

```sh
lesson_build_dir=$(mktemp -d)
for name in rejected.rs missing_field.rs optional_field.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "examples/diagnostics/$name"
done
```

期待する診断と直し方は次のとおり。修正は配布ファイルではなくコピーで行う。

- rejected.rs：E0004。`Failed` と `NotRun` の腕を足す。
- missing_field.rs：E0063。既存の生成箇所に `fail_on: None` を書く。
- optional_field.rs：E0308。`if let Some((level, count))` で分解する。

## 5. スターターの初期状態を確認する

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements
```

初期状態は5件成功・1件失敗・4件保留。

## 6. JSON に fail_on を加える

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml --all-targets
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements json_reports_fail_on_only_when_given
cargo test --locked --manifest-path exercises/starter/Cargo.toml -- --include-ignored
```

[実装の契約](../exercises/README.md)に従って変更する。`Report` に項目を足した直後の `cargo check` のエラーが、直す場所の一覧になる。

## 7. 整形と静的検査

```sh
cargo fmt --manifest-path exercises/starter/Cargo.toml --all -- --check
cargo clippy --manifest-path exercises/starter/Cargo.toml --all-targets --locked -- -D warnings
```

## 8. 事後課題へ

保留の4件を `cargo test --locked -- --include-ignored` で通す。あわせて、最終成果物の作業PRの説明（テンプレートに沿う）と Sustain の記録（リリースノート・運用手順・既知の制約・受け入れ条件つきの Follow-up・次の Manifest）を提出する。凍結した `tests/requirements.rs` は書き換えない。

詳細は[課題](../assignments/homework.md)。
