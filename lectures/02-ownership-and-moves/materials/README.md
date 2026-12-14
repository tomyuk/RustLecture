# 第2回 講義資料

- [textbook.md](textbook.md)：14章の詳細本文。概念、短い実行例、逐次説明、誤解しやすい点。
- [hands-on.md](hands-on.md)：実行位置、コマンド、期待出力、診断例、演習の操作。
- [slides.md](slides.md)：18枚のMarkdown投影原稿。PPTX/PDFへは未変換。
- [instructor-guide.md](instructor-guide.md)：120分の進行と支援方法。
- [review-questions.md](review-questions.md)：問いと確認ポイント。
- [design-note.md](design-note.md)：元シラバスから具体化した点と未解決事項。
- [validation.md](validation.md)：検証環境、結果、確認範囲。

図はfigures/、本文の表はfigures/tables/へ配置する。本文ではPNGを表示し、図の編集用SVGと、表の編集用Markdownも保持する。元の表へ進むテキスト版リンクも本文に置く。

図表の再生成は、講座ルートからpython3 lectures/02-ownership-and-moves/scripts/render-materials.pyで行う。PythonのPillow、日本語フォント、fc-match、rsvg-convertが必要。Rustの実行だけならこれらは不要。
