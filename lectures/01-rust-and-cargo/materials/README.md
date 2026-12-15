# 講義資料

- [講義テキスト](textbook.md)：概念説明、Python・Javaとの比較、コードの読み方。
- [ハンズオン](hands-on.md)：受講者が順に実行する操作と期待結果。
- [スライド原稿](slides.md)：18枚の投影用原稿。
- [講師用進行ガイド](instructor-guide.md)：120分の進行、問いかけ、支援方法。
- [理解確認](review-questions.md)：質問と、講師が確認する答えの要点。
- [検証記録](validation.md)：コードと教材構成の確認結果。
- [設計差分](design-note.md)：元シラバスからの具体化。

## 本文に組み込んだPNG図

| ファイル | 掲載位置・目的 |
| --- | --- |
| [cargo-command-flow.png](figures/cargo-command-flow.png) | 2.3：Cargoの各コマンドが何を作成・実行するか |
| [tail-expression-semicolon.png](figures/tail-expression-semicolon.png) | 6.2：末尾式とセミコロンによる本体の型の違い |
| [maximum-update-flow.png](figures/maximum-update-flow.png) | 10.4：最大値の更新の分岐と、Someで包む処理 |

本文には幅2200ピクセルのPNGを使用し、代替テキストと読み方を記載した。同名のSVGは編集用の原本として残している。

## 本文の表

本文内の15個の表はPNGとして表示している。保存先はfigures/tables/で、table-01.pngからtable-16.pngまでを掲載順に対応させた。table-11は、マッチガードを第2回へ移したため欠番である。本文から表のテキスト版へはリンクしない。同名のMarkdownは編集用データ、SVGは描画用データである。一次資料のURLは本文に通常のリンクとして残した。

表を更新するときはfigures/tables/の該当Markdownを編集し、リポジトリのルートから次を実行する。

```sh
python3 lectures/01-rust-and-cargo/scripts/render-textbook-tables.py
```

変換にはPythonのPillow、日本語フォント、fc-match、rsvg-convertが必要。スクリプトは現在の本文の16表と列構成に対応している。表や列の追加・削除時にはスクリプトの列幅設定も更新する。
