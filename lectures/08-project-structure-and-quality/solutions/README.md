# 第8回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## summarize_text

parserへ文字列を渡し、成功したレコードをengineへ渡す。ファイルへ依存しない入口を公開する。

## run_path

inputの読取、summarize_text、outputの書込を順に呼ぶ。解析前に成功メッセージを出力しない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0603の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

高度なオプション解析、巨大入力の逐次処理、配布バイナリの作成、OSごとの全条件の検証は含めない。
