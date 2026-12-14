# 第8回 講義本文・操作・PNG図表と講師資料

[教材案内](../README.md) / [講義本文](../materials/textbook.md)

[ハンズオン](hands-on.md)、[投影原稿](slides.md)、[講師ガイド](instructor-guide.md)、[理解確認](review-questions.md)、[検証](validation.md)を収録する。本文の図と表はPNG、編集用SVGと表のMarkdownも保持する。

## 再生成と検証

講座ルートからpython3 lectures/08-project-structure-and-quality/scripts/render-materials.pyでPNGを再生成し、python3 lectures/08-project-structure-and-quality/scripts/verify-materials.pyで配布時の初期状態を確認する。

図の編集情報はfigures/figure-specs.json、表の元データはfigures/tables/table-*.md。図の描画にはshared/scripts/render-lesson.py、PythonのPillow、日本語フォント、fc-match、rsvg-convertを使う。これらはRustプログラムの実行には不要。
