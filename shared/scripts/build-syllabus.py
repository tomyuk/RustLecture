#!/usr/bin/env python3
"""Build docs/syllabus.md by concatenating each lesson's syllabus.md.

Usage: python3 shared/scripts/build-syllabus.py
Edit the per-lesson syllabus.md files; this file only joins them (headings shifted one level down).
"""
from pathlib import Path
import re
BASE=Path(__file__).resolve().parents[2]
HEAD="""# Rust講座 全13回シラバス

> Author: Tomoyuki Kano
> 作成日: 2026-12-13 / 改訂: 2026-12-14
> 状態: 全13回の教材を整備済み（第2次改稿）。授業での検証前。

対象：Python・Ruby・Javaなどでの開発経験者。全13回、各120分。各回の事後課題は1〜2時間程度、最終課題は別途3時間程度を想定する。第3回から第13回まで、ログ集計CLI `logsum` を一つ育て、第13回に最終成果物として発表する。

このファイルは各回の syllabus.md を連結した閲覧用文書で、`python3 shared/scripts/build-syllabus.py` で生成する。内容の変更は各回の syllabus.md で行う。
"""
TAIL="""## 最終課題と評価方法

[最終課題と評価方法](assessment.md)を参照する。作業起点は [project/logsum](../project/README.md)、発表の進め方は[第13回の最終成果物の発表と相互レビュー](../lectures/13-ai-review-and-mdes-sustain/assignments/final-presentation.md)にある。"""
def main():
    parts=[HEAD]
    for n in range(1,14):
        text=next((BASE/'lectures').glob(f'{n:02}-*/syllabus.md')).read_text()
        text='\n'.join(l for l in text.splitlines() if not l.startswith('Author:'))
        # Lesson links are relative to the lesson folder; rebase them onto docs/.
        folder=next((BASE/'lectures').glob(f'{n:02}-*')).name
        text=re.sub(r'\]\((?!https?://|#|\.\./)([^)]+)\)',lambda m:f'](../lectures/{folder}/{m.group(1)})',text)
        text=re.sub(r'\]\(\.\./\.\./([^)]+)\)',r'](../\1)',text)
        text=re.sub(r'^(#+) ',lambda m:'#'+m.group(1)+' ',text,flags=re.M)
        parts.append(re.sub(r'\n{3,}','\n\n',text).strip())
    parts.append(TAIL)
    (BASE/'docs/syllabus.md').write_text('\n\n'.join(parts)+'\n')
    print('docs/syllabus.md rebuilt')
if __name__=='__main__':main()
