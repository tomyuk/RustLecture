# 四つの判定と、第12回の提案

| 提案 | 判定 | 主な観点 | 理由 |
| --- | --- | --- | --- |
| exit-early | Reject | 保存・逸脱リスク | 出力の前に終了し、レポートを保つという要求を壊す。ADR-0001 の判定の位置を覆す |
| count-rejected | Reject | 逸脱リスク | 読み飛ばした行を数えないという決定を書き換える。要求として検討するなら新しい Manifest |
| extra-clone | Request Changes | 補完 | 契約はすべて満たす。理由のない複製（`to_vec`）を消せば Accept |
