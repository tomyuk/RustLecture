# 第11回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs。

## parse_args

旧形式PATHと、新形式--min-level LEVEL PATHを受け付ける。既定はINFO。未知のレベル、引数不足・過多、予約したオプション単独を拒否する。パスはOsStringから保持する。

## summarize_filtered

まず全行をparse_textで検証し、その後、minimum以上だけ集計する。抽出で除外される行の不正も、元の行番号を付けてErrにする。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0004の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

実AIの精度、生産性、モデル間比較は測定していない。予約した--min-levelというファイルは./--min-levelで指定する。他の先頭が-のパスは従来どおり受理する。OS別のパスの全条件は未検証。
