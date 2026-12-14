# 11.1 戻り値の正しさを確かめる

| テスト | 主な確認対象 | 典型的な誤り |
| --- | --- | --- |
| marker_for_ascii | マーカーの内容と位置 | 空白を落とす、先頭へ付ける |
| marker_for_empty | 空入力の扱い | 空入力を勝手に拒否する |
| marker_preserves_japanese | 原文保持 | 内容を固定の英字へ置き換える |
| measure_ascii_before_marking | 測定の時点 | 追加した後の長さを返す |
| measure_empty_before_marking | 元の長さ0 | マーカーの長さを返す |
| measure_utf8_bytes_not_characters | UTF-8のバイト数 | charsの個数を返す |
