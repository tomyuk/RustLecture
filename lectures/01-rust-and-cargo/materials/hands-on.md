# 第1回 ハンズオン

Author: Tomoyuki Kano  
作成日: 2026-12-13

## 0. 実行する場所を確認する

ターミナルの表示名ではなく、pwdとlsで位置を確認します。以下の最初のcdだけは、講座リポジトリのルートで実行してください。

```sh
cd lectures/01-rust-and-cargo
pwd
rustc --version
cargo --version
```

以後のコマンドはこのディレクトリを基準にしています。依存クレートはないため、ツールチェーンの準備が済んでいれば外部サービスへ接続せず進められます。

## 1. 動く例を確認する（20〜35分）

```sh
cargo check --locked --manifest-path examples/demo/Cargo.toml
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin basics
```

標準出力の期待値は次のとおりです。Cargo自身のビルド表示は別に出ます。

```text
count=3
label=records
```

examples/demo/src/bin/basics.rsを開き、countを更新する場所とlabelの値が決まる場所を探します。入力配列を空に変えた場合の出力を予測してから実行します。比較が済んだら元に戻してください。

## 2. テストと実行を区別する（35〜45分）

```sh
cargo test --locked --manifest-path examples/demo/Cargo.toml
cargo run --locked --manifest-path examples/demo/Cargo.toml --bin summary
```

summaryの出力は次のとおりです。

```text
count=3 total=11 maximum=Some(8)
```

テストでは結果の値を確認します。表示が出たことだけで成功と判断せず、test resultと失敗件数を読みます。

## 3. 診断を読む（45〜70分）

失敗例は通常のCargoビルドに含めていません。次のコマンドは意図的に失敗します。出力先は既存ファイルを上書きしない一時ディレクトリです。

```sh
lesson_build_dir=$(mktemp -d)
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/immutable.rs
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/semicolon.rs
rustc --edition=2024 --out-dir "$lesson_build_dir" examples/diagnostics/branch_type.rs
```

| ファイル | 読むポイント | 修正の方向 |
| --- | --- | --- |
| immutable.rs | 更新しようとした束縛 | 更新が必要ならmutを付ける |
| semicolon.rs | 関数が返す型と末尾式 | i32を返す意図なら末尾の不要なセミコロンを外す |
| branch_type.rs | ifの二つの分岐の型 | 両方の分岐を同じ意味の型へ揃える |

各ファイルを演習用のコピーへ写して一つずつ直します。元の診断例は検証用に変更せず残してください。

## 4. まずテストを失敗させる（70〜80分）

```sh
cargo check --locked --manifest-path exercises/starter/Cargo.toml
cargo test --locked --manifest-path exercises/starter/Cargo.toml
```

checkは成功しますが、testは6件失敗し、事後課題用の4件はignoredになります。todo!は未実装を示し、実行するとパニックになるためです。ビルドできることと、要求を満たすことの違いを確認します。

## 5. 一つずつ成功へ変える（80〜105分）

exercises/starter/src/lib.rsのsummarizeだけを編集します。最初は次で空入力に絞って実行します。

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml empty_input
```

空入力の期待値を満たしたら、one_value、mixed_signs、negative_onlyへ進みます。テストの期待値を書き換えて通すのではなく、実装を修正します。最後に全体を実行し、授業内の6件が成功することを確認します。

```sh
cargo test --locked --manifest-path exercises/starter/Cargo.toml
cargo fmt --manifest-path exercises/starter/Cargo.toml --all -- --check
```

整形検査で差が出た場合は、最後の-- --checkを外したcargo fmtで整えます。

## 6. 意味を確認する（105〜120分）

空入力とゼロ一件の結果を比較し、maximumのNoneとSome(0)がなぜ異なるかを説明します。負の値だけのテストを外すと、どんな誤実装を見逃すかも記録してください。

演習中は解答を先に読む必要はありません。つまずいた場合は[問題文のヒント](../exercises/README.md)を順に使います。
