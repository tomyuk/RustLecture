# 第11回 ハンズオン

Author: Tomoyuki Kano

作成日: 2026-12-14

## 0. 場所と前提を確認する

最初の cd は講座リポジトリのルートで実行する。以後は第11回のフォルダが基準。

```sh
cd lectures/11-ai-specification-and-delegation
pwd
rustc --version
cargo --version
```

## 1. まず結果を予測する

examples/demo/src/main.rs と src/gate.rs を開き、`main` がどこで終了コードを決めるかを図にする。総合レビューの改善候補から「CIで ERROR を見落とさない」を選び、`logsum` に `--fail-on LEVEL` を加える。実装の前に Manifest・既存の契約・ADR・受け入れテストを書き、テストを凍結してから、AIへの依頼文と `src/gate.rs` の実装に進む。

`--fail-on error` を付けて sample.log を集計したとき、標準出力・標準エラー・終了コードがそれぞれどうなるかを予測する。

## 2. 動く例を実行する

```sh
cargo run --locked --manifest-path examples/demo/Cargo.toml -- ../../shared/data/sample.log --fail-on error
echo "status=$?"
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin exit_codes
cargo test --locked --manifest-path examples/demo/Cargo.toml
```

上の実行で期待する標準出力（Cargoのビルド表示は含めない）：

```text
files=1 INFO=2 WARN=1 ERROR=1 rejected=0
   1 再試行
   1 接続失敗
```

標準エラーには `logsum: ERROR 以上の記録が 1 件あります` が出て、`status=3` になる。`--fail-on` を外すと、同じ標準出力で `status=0` になることも確かめる。テストは実AIへの送信なしで再現できる。

## 3. コンパイル診断を予測してから見る

examples/diagnostics/ の三つの診断例を開き、可否、問題になりそうな行、その理由を書く。その後、次を実行する。意図的に失敗するコマンドである。

```sh
lesson_build_dir=$(mktemp -d)
for name in rejected.rs exit_code_type.rs renamed_api.rs; do
  rustc --edition=2024 --out-dir "$lesson_build_dir" "examples/diagnostics/$name"
done
```

期待する診断と直し方は次のとおり。修正は配布ファイルではなくコピーで行う。

- rejected.rs：E0004。`Verdict::Fail` の腕を足す。`_ =>` で直す場合との違いを説明する。
- exit_code_type.rs：E0308。`ExitCode::from(3)` を返す。
- renamed_api.rs：E0425。テストではなく実装の名前を契約の `count_at_least` に戻す。

## 4. スターターの初期状態を確認する

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements
```

初期状態は check 成功、test は3件成功・3件失敗・4件保留。失敗は未実装の `todo!` によるもので、配布時に意図した状態。成功している3件は既存の契約を守るテストである。

## 5. 一つずつ成功させる

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements fail_on_error_exits_3_after_full_report
cargo test --locked --manifest-path exercises/starter/Cargo.toml --test requirements higher_levels_also_count
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

[実装の契約](../exercises/README.md)に従って `src/gate.rs` を実装する。AIの提案を使う場合は、[本文第11節](textbook.md)の五つの手順を通してから採用する。tests/requirements.rs は凍結されていて、書き換えない。追加のテストは別のファイル（たとえば tests/mine.rs）に書く。

## 6. 整形と静的検査

```sh
cargo fmt --manifest-path exercises/starter/Cargo.toml --all -- --check
cargo clippy --manifest-path exercises/starter/Cargo.toml --all-targets --locked -- -D warnings
```

整形差があれば、最後の -- --check を外して整える。`gate.rs` の `#![allow(unused)]` は実装後に外す。

## 7. 事後課題へ

保留の4件（`skipped_lines_never_count`・`any_file_can_trigger`・`every_load_path_agrees`・`json_output_is_unchanged`）を `cargo test --locked -- --include-ignored` で通す。凍結した `tests/requirements.rs` は書き換えない。あわせて、自分の Manifest・ADR・AIへの依頼文と、採用手順の記録（どの手順で何を見つけたか）を提出する。

保留の4件は `cargo test --locked -- --include-ignored` で実行する。詳細は[課題](../assignments/homework.md)。
