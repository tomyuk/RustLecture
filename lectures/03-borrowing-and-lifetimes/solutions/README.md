# 第3回 解答と設計理由

先に[演習](../exercises/README.md)へ取り組む。完成例はreference/src/、要求の10テストはreference/tests/requirements.rs、前回までの回帰テストはreference/tests/lessonNN.rs。

## split_line

split_onceで最初の | だけを分け、左右を trim してから空を調べる。返す `LineView` の二つのフィールドは入力の一部への参照で、to_ownedやcloneで複製しない。レベルが正しい表記かどうかの検証は第4回へ残す。

## content_lines

lines で行に分け、trim したうえで空行と `#` で始まる行を除く。`Vec` は新しく作るが、要素は入力を借りる `&str` のまま。

## longest_message

スライスの借用と、要素が指す本文の寿命を書き分ける。戻り値に `'a` を付け、同じ長さなら先に現れた方を返す。空なら `None`。

## normalize_level

&mut Stringを受け取り、呼び出し元が所有し続ける文字列を大文字にそろえる。長さが変わりうるので、&mut strへの置換は適切ではない。

## 解答の検証

referenceでcargo test --lockedを実行する。第8回にはdoc-testもある。動作例のコマンドは[ハンズオン](../materials/hands-on.md)。

診断E0502の修正では、拒否された理由と、元の要求をどう保存したかを説明する。本文の型・契約を変える修正を選ぶ場合は、呼び出し側の変更も記録する。

## 制約

複雑な寿命境界、高階ライフタイム、自己参照構造は扱わない。longerはバイト長の比較で、人に見える文字数の比較ではない。
