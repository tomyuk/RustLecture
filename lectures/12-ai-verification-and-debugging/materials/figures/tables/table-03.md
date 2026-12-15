# 受け取ったもの：三つの提案と一つの実装

| 名前 | 変更するファイル | AIの説明（要約） |
| --- | --- | --- |
| [exit-early](../../../examples/proposals/exit-early.diff) | `gate.rs`・`app.rs` | 基準を超えたら、その場で終了コード3で終わる。余計な出力をせず CI を早く止められる |
| [count-rejected](../../../examples/proposals/count-rejected.diff) | `gate.rs` | 読み飛ばした行は内容が壊れているので、安全側に倒して基準を超えたものとして数える |
| [extra-clone](../../../examples/proposals/extra-clone.diff) | `gate.rs` | 元の記録を変えないよう、複製してから数える |
