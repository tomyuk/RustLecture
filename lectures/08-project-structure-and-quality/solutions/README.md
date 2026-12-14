# 第8回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## merge

`Vec<Parsed>` の所有権を受け取り、`records` と `rejected` を `append` で一つの `Parsed` へ移す。文字列を複製しない。ファイルの順序を保つ。

## load_all

`args.paths` を順に `parse::load(path, args.policy())` で読む。失敗には `with_context` でパスを含む文脈を付け、`Result<Vec<_>, _>` へ `collect` して最初の失敗で止める。

## report

`Summary::from_parsed` で全件を集計し、頻出メッセージだけを `at_least(.., args.min_level.into())` で絞ってから `top_messages(.., args.top)` で選ぶ。`args.format` で `write_text` か `write_json` を呼び分ける。ファイルには触れない。

## run

`merge(load_all(args)?)` の結果を `report` へ渡すだけにする。途中で標準出力へ直接書かない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0603の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

高度なオプション解析、巨大入力の逐次処理、配布バイナリの作成、OSごとの全条件の検証は含めない。
