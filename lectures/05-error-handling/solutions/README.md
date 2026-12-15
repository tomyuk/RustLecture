# 第5回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## parse_line

split_onceで最初の | だけを分け、左右を trim する。区切りがなければ `MissingSeparator`、どちらかが空なら `EmptyField`、レベルが不明なら `UnknownLevel(表記)` を、渡された行番号と一緒に `ParseError` で返す。

## parse_text

lines と enumerate で行番号（1始まり、空行と `#` 行も数える）を付け、空行と `#` 行は読み飛ばす。`(parse_line の結果, policy)` の組で `match` し、`Stop` なら最初の `Err` を返し、`Skip` なら `Parsed::rejected` に集めて続ける。

## load

fs::read_to_string の失敗は `map_err` で `LoadError::Io { path, source }` にしてファイル名を残す。解析の失敗は `?` が `#[from]` の `From` で `LoadError::Parse` に変換する。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0277の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

入力を全体読み込みする。巨大ファイル、複数エラーをまとめる継続方式、他OSの権限差は未検証。
