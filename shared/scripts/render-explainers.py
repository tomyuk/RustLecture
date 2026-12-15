#!/usr/bin/env python3
"""Render a lesson's explanatory diagrams from materials/figures/explainers.json and place them.

Each entry:
  name     file stem (figures/<name>.svg and .png)
  title    heading drawn in the figure
  alt      alternative text (no ']')
  caption  text after "図N："
  heading  the textbook heading (prefix match) after whose first paragraph the figure goes
  nodes    [{"id","x","y","w","h","t","b","tone"}]  tone: blue, green, red, gray, yellow
  edges    [[from, to, label?]]  arrows between node centres, routed orthogonally
  texts    [[x, y, text, size?, bold?]]

Usage:
  python3 shared/scripts/render-explainers.py 3            # render and insert (idempotent)
  python3 shared/scripts/render-explainers.py 3 --render-only
After insertion, figure captions (図N) and in-text references are renumbered in reading order.
"""
from pathlib import Path
from xml.etree import ElementTree as ET
import argparse, json, re, subprocess

from PIL import ImageFont

BASE = Path(__file__).resolve().parents[2]
NS = 'http://www.w3.org/2000/svg'
ET.register_namespace('', NS)
SPACE = '{http://www.w3.org/XML/1998/namespace}space'
WIDTH = 1100


def font(query, size):
    path = subprocess.run(['fc-match', '-f', '%{file}', query], capture_output=True, text=True, check=True).stdout
    return ImageFont.truetype(path, size, index=0)


FONTS = {}


def face(kind, size):
    key = (kind, size)
    if key not in FONTS:
        query = {'sans': 'Noto Sans CJK JP:style=Regular', 'bold': 'Noto Sans CJK JP:style=Bold',
                 'mono': 'Noto Sans Mono CJK JP:style=Regular'}[kind]
        FONTS[key] = font(query, size)
    return FONTS[key]


TOKEN = re.compile(r"[\x21-\x7e]+[、。，）」』]*|\s+|.[、。，）」』]*", re.S)
TONES = {'blue': ('#f2f6fa', '#bdcdd9'), 'green': ('#eaf6f2', '#9fcdb9'), 'red': ('#fbefee', '#e2aaa4'),
         'gray': ('#f4f4f4', '#c9c9c9'), 'yellow': ('#fdf7e3', '#e3cf8a'), 'white': ('#ffffff', '#bdcdd9')}


def runs(text):
    out = []
    for i, part in enumerate(text.split('`')):
        if part:
            out.append((part, i % 2 == 1))
    return out


def wrap(text, width, size, bold=False):
    lines, line, used = [], [], 0.0
    for part, code in runs(text):
        f = face('mono' if code else ('bold' if bold else 'sans'), size)
        for t in TOKEN.findall(part):
            if t == '\n':
                lines.append(line)
                line, used = [], 0.0
                continue
            w = f.getlength(t)
            if t.isspace():
                if line:
                    line.append((t, code))
                    used += w
                continue
            if used + w > width and line:
                while line and line[-1][0].isspace():
                    used -= f.getlength(line.pop()[0])
                lines.append(line)
                line, used = [], 0.0
            if w > width:
                for ch in t:
                    cw = f.getlength(ch)
                    if used + cw > width and line:
                        lines.append(line)
                        line, used = [], 0.0
                    line.append((ch, code))
                    used += cw
                continue
            line.append((t, code))
            used += w
    lines.append(line)
    return [l for l in lines if l] or [[]]


def node(parent, tag, attrs=None, text=None):
    item = ET.SubElement(parent, f'{{{NS}}}{tag}', attrs or {})
    item.text = text
    return item


class Canvas:
    def __init__(self, title, desc, height):
        self.h = height
        self.root = ET.Element(f'{{{NS}}}svg', {'width': str(WIDTH), 'height': str(height), 'viewBox': f'0 0 {WIDTH} {height}',
                                                'role': 'img', 'aria-labelledby': 'title desc'})
        node(self.root, 'title', {'id': 'title'}, title)
        node(self.root, 'desc', {'id': 'desc'}, desc)
        node(self.root, 'style', text='text{font-family:"Noto Sans CJK JP",sans-serif;fill:#193247}'
                                      '.c{font-family:"Noto Sans Mono CJK JP",monospace;fill:#7a2e0e}'
                                      '.l{fill:#445d70}')
        defs = node(self.root, 'defs')
        marker = node(defs, 'marker', {'id': 'arrow', 'viewBox': '0 0 10 10', 'refX': '9', 'refY': '5',
                                       'markerWidth': '7', 'markerHeight': '7', 'orient': 'auto'})
        node(marker, 'path', {'d': 'M0 0 L10 5 L0 10 Z', 'fill': '#60798d'})
        node(self.root, 'rect', {'width': str(WIDTH), 'height': str(height), 'fill': 'white'})
        self.text(32, 47, title, 28, True)

    def text(self, x, y, value, size=24, bold=False, cls=None, width=None):
        lines = wrap(value, width, size, bold) if width else [runs(value)]
        for i, line in enumerate(lines):
            attrs = {'x': str(x), 'y': str(y + i * int(size * 1.42)), 'font-size': str(size), SPACE: 'preserve'}
            if bold:
                attrs['font-weight'] = '700'
            if cls:
                attrs['class'] = cls
            t = node(self.root, 'text', attrs)
            for part, code in line:
                node(t, 'tspan', {'class': 'c'} if code else {}, part)
        return len(lines)

    def box(self, n):
        fill, stroke = TONES[n.get('tone', 'blue')]
        x, y, w, h = n['x'], n['y'], n['w'], n['h']
        node(self.root, 'rect', {'x': str(x), 'y': str(y), 'width': str(w), 'height': str(h), 'rx': '12',
                                 'fill': fill, 'stroke': stroke, 'stroke-width': '1.8'})
        size = n.get('size', 22)
        used = 0
        if n.get('t'):
            used = self.text(x + 18, y + 34, n['t'], size + 1, True, width=w - 36)
        if n.get('b'):
            self.text(x + 18, y + 34 + used * int((size + 1) * 1.42) + (6 if used else 0), n['b'], size, width=w - 36)

    def arrow(self, a, b, label=None, via=None):
        ax, ay, aw, ah = a['x'], a['y'], a['w'], a['h']
        bx, by, bw, bh = b['x'], b['y'], b['w'], b['h']
        acx, acy, bcx, bcy = ax + aw / 2, ay + ah / 2, bx + bw / 2, by + bh / 2
        if via == 'h' or (via is None and (bx >= ax + aw or bx + bw <= ax) and not (by >= ay + ah + 20 or by + bh <= ay - 20)):
            sx = ax + aw if bcx > acx else ax
            ex = bx if bcx > acx else bx + bw
            sy = ey = (max(ay, by) + min(ay + ah, by + bh)) / 2 if min(ay + ah, by + bh) > max(ay, by) else None
            if sy is None:
                sy, ey = acy, bcy
                mid = (sx + ex) / 2
                d = f'M{sx:.0f} {sy:.0f} H{mid:.0f} V{ey:.0f} H{ex:.0f}'
            else:
                d = f'M{sx:.0f} {sy:.0f} H{ex:.0f}'
            lx, ly = (sx + ex) / 2 - 9 * len(label or '') , sy - 12
        else:
            down = bcy > acy
            sy = ay + ah if down else ay
            ey = by if down else by + bh
            lo, hi = max(ax, bx), min(ax + aw, bx + bw)
            if hi - lo > 40:
                sx = ex = (lo + hi) / 2
                d = f'M{sx:.0f} {sy:.0f} V{ey:.0f}'
            else:
                sx, ex = acx, bcx
                mid = (sy + ey) / 2
                d = f'M{sx:.0f} {sy:.0f} V{mid:.0f} H{ex:.0f} V{ey:.0f}'
            lx, ly = ex + 10, (sy + ey) / 2 + 8
        node(self.root, 'path', {'d': d, 'fill': 'none', 'stroke': '#60798d', 'stroke-width': '2.5', 'marker-end': 'url(#arrow)'})
        if label:
            self.text(int(lx), int(ly), label, 19, cls='l')

    def save(self, path):
        ET.ElementTree(self.root).write(path, encoding='utf-8', xml_declaration=True)
        subprocess.run(['rsvg-convert', '-w', str(2 * WIDTH), '-o', str(path.with_suffix('.png')), str(path)], check=True)


def render(folder, spec):
    nodes = {n['id']: n for n in spec['nodes']}
    bottom = max([n['y'] + n['h'] for n in spec['nodes']] + [t[1] + 20 for t in spec.get('texts', [])])
    desc = spec['alt']
    c = Canvas(spec['title'], desc, bottom + 36)
    for e in spec.get('edges', []):
        c.arrow(nodes[e[0]], nodes[e[1]], e[2] if len(e) > 2 else None, e[3] if len(e) > 3 else None)
    for n in spec['nodes']:
        c.box(n)
    for t in spec.get('texts', []):
        c.text(t[0], t[1], t[2], t[3] if len(t) > 3 else 22, bool(t[4]) if len(t) > 4 else False,
               width=t[5] if len(t) > 5 else None)
    c.save(folder / (spec['name'] + '.svg'))


FIG = re.compile(r'^!\[[^\]]*\]\(figures/(?!tables/)[^)]+\.png\)\n\n図(\d+)：', re.M)


def place(book, specs):
    text = book.read_text(encoding='utf-8')
    for spec in specs:
        image = f"figures/{spec['name']}.png"
        if image in text:
            continue
        assert ']' not in spec['alt'], spec['name']
        lines = text.split('\n')
        idx = next(i for i, l in enumerate(lines) if l.startswith('#') and l.lstrip('#').strip().startswith(spec['heading']))
        j = idx + 1
        while j < len(lines) and not lines[j].strip():
            j += 1
        if spec.get('after'):
            j = next(i for i in range(idx, len(lines)) if spec['after'] in lines[i])
            fence = lines[j].startswith(('```', '~~~'))
            while j + 1 < len(lines) and (lines[j + 1].strip() or fence):
                j += 1
                if lines[j].startswith(('```', '~~~')):
                    fence = not fence
                    if not fence:
                        break
        elif spec.get('position') == 'section-end':
            k, fence = j, False
            while k < len(lines) and (fence or not lines[k].startswith('#')):
                if lines[k].startswith(('```', '~~~')):
                    fence = not fence
                k += 1
            j = k - 1
            while not lines[j].strip():
                j -= 1
        if not spec.get('after') and spec.get('position') != 'section-end':
            fence = False
            while j < len(lines):
                if lines[j].startswith(('```', '~~~')):
                    fence = not fence
                if not fence and not lines[j].strip():
                    break
                j += 1
            j -= 1
        block = ['', f"![{spec['alt']}]({image})", '', f"図0：{spec['caption']}"]
        lines[j + 1:j + 1] = block
        text = '\n'.join(lines)
    # renumber 図N in reading order; references in prose follow the old numbers
    order = [int(m.group(1)) for m in FIG.finditer(text)]
    mapping, counter = {}, 0
    new_numbers = []
    for old in order:
        counter += 1
        new_numbers.append(counter)
        if old:
            mapping[old] = counter
    parts = re.split(r'(^```.*?^```|^~~~.*?^~~~)', text, flags=re.S | re.M)
    for i in range(0, len(parts), 2):
        parts[i] = re.sub(r'図(\d+)(?!：)', lambda m: '図' + str(mapping.get(int(m.group(1)), int(m.group(1)))), parts[i])
    text = ''.join(parts)
    it = iter(new_numbers)
    text = FIG.sub(lambda m: m.group(0)[:m.start(1) - m.start(0)] + str(next(it)) + '：', text)
    book.write_text(text, encoding='utf-8')
    return mapping


def main():
    p = argparse.ArgumentParser()
    p.add_argument('lesson', type=int)
    p.add_argument('--render-only', action='store_true')
    args = p.parse_args()
    root = next((BASE / 'lectures').glob(f'{args.lesson:02}-*'))
    folder = root / 'materials/figures'
    specs = json.loads((folder / 'explainers.json').read_text(encoding='utf-8'))
    for spec in specs:
        render(folder, spec)
    mapping = {} if args.render_only else place(root / 'materials/textbook.md', specs)
    print(f'Lesson {args.lesson}: {len(specs)} explanatory figures rendered; renumbered {mapping}')


if __name__ == '__main__':
    main()
