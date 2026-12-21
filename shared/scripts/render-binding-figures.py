#!/usr/bin/env python3
"""第1回 4.3 の図（代入・シャドーイング・隠れた変数への書き込み）を SVG で生成する。

PNG は Playwright で SVG を2倍の解像度で撮影して作る（--png）。
出力先：lectures/01-rust-and-cargo/materials/figures/binding-*.svg / .png
"""
import html, pathlib, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / 'lectures/01-rust-and-cargo/materials/figures'

W = 920
TONE = {
    'A': ('#1f6b45', '#e2f1e8', 'A 外側'),
    'B': ('#b85400', '#fdebd8', 'B 内側'),
}
GRAY = '#8a949c'
FONT = '"Noto Sans CJK JP","IPAGothic",sans-serif'
MONO = '"Noto Sans Mono CJK JP","IPAGothic",monospace'


def esc(s):
    return html.escape(s, quote=False)


def figure(name, title, desc, head_mid, rows, group=None, note=''):
    """rows: dict(scene, code, name, sub, region, value, old, hidden)"""
    top, rh, gap = 112, 100, 16
    ys, y = [], top
    for i, _ in enumerate(rows):
        if group and i == group[0]:
            y += 34  # 「同じ瞬間」の札の分
        ys.append(y)
        y += rh + gap
        if group and i == group[1]:
            y += 8
    height = y + (70 if note else 40)
    o = [f'<?xml version="1.0" encoding="utf-8"?>',
         f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{height}" viewBox="0 0 {W} {height}" role="img" aria-labelledby="title desc">',
         f'<title id="title">{esc(title)}</title><desc id="desc">{esc(desc)}</desc>',
         f'<style>text{{font-family:{FONT};fill:#193247}}.c{{font-family:{MONO};fill:#7a2e0e}}.l{{fill:#445d70}}</style>',
         '<defs>'
         '<marker id="ar" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L10 5 L0 10 Z" fill="#3d5568"/></marker>'
         f'<marker id="ag" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0 L10 5 L0 10 Z" fill="{GRAY}"/></marker>'
         '<marker id="at" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto"><path d="M0 0 L10 5 L0 10 Z" fill="#9aabb8"/></marker>'
         '</defs>',
         f'<rect width="{W}" height="{height}" fill="white"/>',
         f'<text x="28" y="44" font-size="26" font-weight="700">{esc(title)}</text>']
    # 列見出し
    o.append(f'<text x="60" y="92" font-size="17" class="l">場面とコード</text>')
    o.append(f'<text x="488" y="92" font-size="17" class="l" text-anchor="middle">{esc(head_mid)}</text>')
    o.append(f'<text x="752" y="92" font-size="17" class="l" text-anchor="middle">領域 ｜ 値</text>')
    # 実行の進行（上から下へ）
    o.append(f'<path d="M26 {top} V{ys[-1] + rh}" stroke="#9aabb8" stroke-width="3" fill="none" marker-end="url(#at)"/>')
    o.append(f'<text x="26" y="{top - 6}" font-size="14" class="l" text-anchor="middle">実行</text>')
    if group:
        gy0 = ys[group[0]] - 30
        gy1 = ys[group[1]] + rh + 10
        o.append(f'<rect x="44" y="{gy0}" width="{W - 60}" height="{gy1 - gy0}" rx="12" fill="none" stroke="#5c6f80" stroke-width="2" stroke-dasharray="7 5"/>')
        o.append(f'<rect x="60" y="{gy0 - 13}" width="372" height="26" rx="6" fill="white"/>')
        o.append(f'<text x="70" y="{gy0 + 6}" font-size="17" font-weight="700" fill="#3d5568">同じ瞬間：AとBが同時に存在する</text>')
    for r, y in zip(rows, ys):
        cy = y + rh / 2
        # 場面とコード
        o.append(f'<rect x="52" y="{y}" width="330" height="{rh}" rx="10" fill="#f4f6f8" stroke="#d5dde3"/>')
        o.append(f'<text x="68" y="{y + 36}" font-size="19" font-weight="700">{esc(r["scene"])}</text>')
        if r.get('plain'):
            o.append(f'<text x="68" y="{y + 74}" font-size="17" class="l">{esc(r["code"])}</text>')
        else:
            o.append(f'<text x="68" y="{y + 74}" font-size="20" class="c" xml:space="preserve">{esc(r["code"])}</text>')
        # 名前（または式）
        hidden = r.get('hidden', False)
        col = GRAY if hidden else '#3d5568'
        fill = '#eef0f2' if hidden else 'white'
        o.append(f'<rect x="408" y="{cy - 30}" width="160" height="60" rx="30" fill="{fill}" stroke="{col}" stroke-width="2"{" stroke-dasharray=\"6 4\"" if hidden else ""}/>')
        if r.get('sub'):
            o.append(f'<text x="488" y="{cy - 4}" font-size="20" text-anchor="middle" style="fill:{col}">{esc(r["name"])}</text>')
            o.append(f'<text x="488" y="{cy + 19}" font-size="14" text-anchor="middle" style="fill:{col}">{esc(r["sub"])}</text>')
        else:
            o.append(f'<text x="488" y="{cy + 8}" font-size="23" text-anchor="middle" style="fill:{col}">{esc(r["name"])}</text>')
        # 矢印（その箇所の名前・式が指す変数の領域まで）
        mk = 'ag' if hidden else 'ar'
        o.append(f'<path d="M568 {cy} H634" stroke="{GRAY if hidden else "#3d5568"}" stroke-width="2.5" fill="none" marker-end="url(#{mk})"{" stroke-dasharray=\"6 4\"" if hidden else ""}/>')
        # 領域と値
        stroke, tint, label = TONE[r['region']]
        o.append(f'<rect x="640" y="{cy - 38}" width="240" height="76" rx="8" fill="{tint}" stroke="{stroke}" stroke-width="3"/>')
        o.append(f'<rect x="640" y="{cy - 38}" width="74" height="76" rx="8" fill="{stroke}"/>')
        o.append(f'<rect x="700" y="{cy - 38}" width="14" height="76" fill="{stroke}"/>')
        o.append(f'<text x="677" y="{cy + 2}" font-size="26" font-weight="700" text-anchor="middle" style="fill:white">{label[0]}</text>')
        o.append(f'<text x="677" y="{cy + 25}" font-size="14" text-anchor="middle" style="fill:white">{label[2:]}</text>')
        if r.get('old') is not None:
            o.append(f'<text x="742" y="{cy + 12}" font-size="30" text-anchor="middle" style="fill:#7d8a95">{r["old"]}</text>')
            o.append(f'<path d="M724 {cy + 1} H760" stroke="#7d8a95" stroke-width="2.5"/>')
            o.append(f'<text x="784" y="{cy + 10}" font-size="22" text-anchor="middle" class="l">→</text>')
            o.append(f'<text x="832" y="{cy + 13}" font-size="36" font-weight="700" text-anchor="middle">{r["value"]}</text>')
        else:
            o.append(f'<text x="797" y="{cy + 13}" font-size="36" font-weight="700" text-anchor="middle">{r["value"]}</text>')
    if note:
        o.append(f'<text x="52" y="{height - 30}" font-size="16" class="l">{esc(note)}</text>')
    o.append('</svg>')
    return name, '\n'.join(o) + '\n'


FIGS = [
    figure('binding-assignment', '代入：同じ場所に書き込む',
           'x が指す領域はAのまま、記憶された値が10から20に変わる。', '名前',
           [dict(scene='外で宣言', code='int x = 10;', name='x', region='A', value='10'),
            dict(scene='中で代入', code='x = 20;', name='x', region='A', value='20'),
            dict(scene='ブロックを出たあと', code='}', name='x', region='A', value='20')],
           note='矢印：その箇所の名前が、どの変数の領域を指すか。A・Bは説明用の記号。'),
    figure('binding-shadowing', 'シャドーイング：同じ名前で二つの場所',
           '内側の x でBの20が読める間も、Aには10が残っている。', '名前',
           [dict(scene='入る前', code='int x = 10;', name='外側の x', region='A', value='10'),
            dict(scene='内側で宣言した直後', code='int x = 20;', name='内側の x', region='B', value='20'),
            dict(scene='その同じ瞬間の外側', code='x と書いても、この変数には届かない', plain=True, name='外側の x', sub='名前は隠れている', region='A', value='10', hidden=True),
            dict(scene='ブロックを出たあと', code='}', name='外側の x', region='A', value='10')],
           group=(1, 2),
           note='灰色の点線：名前が隠れている状態。隠れていても、Aの変数は存続している。'),
    figure('binding-hidden-write', '隠れている間に、外側の値を書き換える',
           'ポインタでAに30を書いてもBは20のまま。外側で x を読むと30になる。', '式',
           [dict(scene='内側で読む', code='int x = 20;  … x', name='x', region='B', value='20'),
            dict(scene='外側へ書き込む', code='*outer = 30;', name='*outer', region='A', value='30', old='10'),
            dict(scene='もう一度内側で読む', code='x', name='x', region='B', value='20'),
            dict(scene='ブロックを出たあと', code='}  … x', name='x', region='A', value='30')],
           note='*outer が指定する書き込み先を示す。ポインタ outer 自身の記憶領域は省いている。'),
]


def main():
    for name, svg in FIGS:
        (OUT / f'{name}.svg').write_text(svg, encoding='utf-8')
        print('wrote', name + '.svg')
    if '--png' in sys.argv:
        # Node の Playwright で、SVG を2倍の解像度で撮影する
        import json, subprocess
        jobs = [dict(svg=str(OUT / f'{n}.svg'), png=str(OUT / f'{n}.png'), w=W,
                     h=int(svg.split('height="', 1)[1].split('"', 1)[0])) for n, svg in FIGS]
        js = """
const { chromium } = require('playwright');
const fs = require('fs');
(async () => {
  const b = await chromium.launch();
  for (const j of JSON.parse(process.argv[1])) {
    const p = await b.newPage({ viewport: { width: j.w, height: j.h }, deviceScaleFactor: 2 });
    const svg = fs.readFileSync(j.svg, 'utf8').replace(/^<\\?xml[^>]*>/, '');
    await p.setContent('<html><body style="margin:0">' + svg + '</body></html>');
    await p.screenshot({ path: j.png, clip: { x: 0, y: 0, width: j.w, height: j.h } });
    await p.close();
    console.log('wrote', j.png);
  }
  await b.close();
})();
"""
        subprocess.run(['node', '-e', js, json.dumps(jobs)], check=True)

if __name__ == '__main__':
    main()
