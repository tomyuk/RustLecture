#!/usr/bin/env python3
"""Turn the Markdown tables of a lesson textbook into images.

Each table outside code fences becomes figures/tables/table-NN.{md,svg,png}. The .md file keeps
the table source (for review and regeneration). The textbook shows the PNG only.

Usage:
  python3 shared/scripts/render-tables.py 3          # extract inline tables, render, replace
  python3 shared/scripts/render-tables.py 3 --rerender  # re-render from figures/tables/*.md

Requires Pillow, rsvg-convert and the Noto Sans CJK JP fonts.
"""
from pathlib import Path
from xml.etree import ElementTree as ET
import argparse, html, re, subprocess

from PIL import ImageFont

BASE = Path(__file__).resolve().parents[2]
NS = 'http://www.w3.org/2000/svg'
ET.register_namespace('', NS)
WIDTH = 1400
PAD = 18
LINE = 36
SIZE = 24


def font(query):
    path = subprocess.run(['fc-match', '-f', '%{file}', query], capture_output=True, text=True, check=True).stdout
    return ImageFont.truetype(path, SIZE, index=0)


SANS = font('Noto Sans CJK JP:style=Regular')
BOLD = font('Noto Sans CJK JP:style=Bold')
MONO = font('Noto Sans Mono CJK JP:style=Regular')


def segments(cell):
    """Split a Markdown cell into (text, is_code) runs."""
    cell = re.sub(r'\[([^\]]+)\]\([^)]+\)', r'\1', cell)
    cell = cell.replace('**', '')
    runs = []
    for i, part in enumerate(cell.split('`')):
        if part:
            runs.append((html.unescape(part.replace('\\|', '|')), i % 2 == 1))
    return runs or [('', False)]


def measure(text, code, bold):
    return (MONO if code else (BOLD if bold else SANS)).getlength(text)


TOKEN = re.compile(r"[\x21-\x7e]+[、。，）」』]*|\s+|.[、。，）」』]*", re.S)


def tokens(runs):
    """Unbreakable pieces: ASCII words stay whole, CJK breaks per character, closing marks stick."""
    out = []
    for text, code in runs:
        for t in TOKEN.findall(text):
            out.append((t, code))
    return out


def token_width(t, code, bold):
    return measure(t, code, bold)


def wrap(runs, width, bold):
    lines, line, used = [], [], 0.0
    for t, code in tokens(runs):
        w = token_width(t, code, bold)
        if t.isspace():
            if line:
                line.append((t, code))
                used += w
            continue
        if used + w > width and line:
            while line and line[-1][0].isspace():
                used -= token_width(*line.pop(), bold)
            lines.append(line)
            line, used = [], 0.0
        if w > width:  # a single token longer than the column: break by character
            for ch in t:
                cw = measure(ch, code, bold)
                if used + cw > width and line:
                    lines.append(line)
                    line, used = [], 0.0
                line.append((ch, code))
                used += cw
            continue
        line.append((t, code))
        used += w
    lines.append(line)
    return lines


def split_cells(body):
    cells, buf, code = [], '', False
    for i, ch in enumerate(body):
        if ch == '`':
            code = not code
        if ch == '|' and not code and (i == 0 or body[i - 1] != '\\'):
            cells.append(buf)
            buf = ''
            continue
        buf += ch
    cells.append(buf)
    return cells


def node(parent, tag, attrs=None, text=None):
    item = ET.SubElement(parent, f'{{{NS}}}{tag}', attrs or {})
    item.text = text
    return item


def render(source):
    lines = source.read_text(encoding='utf-8').splitlines()
    title = lines[0].removeprefix('# ').replace('`', '')
    raw = [line for line in lines if line.startswith('|')]
    rows = []
    for i, line in enumerate(raw):
        if i == 1:
            continue
        body = line.strip()[1:-1]
        cells = split_cells(body)
        rows.append([segments(cell.strip()) for cell in cells])
    cols = len(rows[0])
    assert all(len(r) == cols for r in rows), (source, [len(r) for r in rows])
    natural = [max(sum(measure(t, c, i == 0) for t, c in row[k]) for i, row in enumerate(rows)) + 2 * PAD for k in range(cols)]
    minimum = [max(max((token_width(t, c, i == 0) for t, c in tokens(row[k]) if not t.isspace()), default=0)
                   for i, row in enumerate(rows)) + 2 * PAD + 6 for k in range(cols)]
    minimum = [min(m, WIDTH * 0.45) for m in minimum]
    if sum(natural) <= WIDTH:
        widths = [n + (WIDTH - sum(natural)) * n / sum(natural) for n in natural]
    elif sum(minimum) >= WIDTH:
        widths = [WIDTH * m / sum(minimum) for m in minimum]
    else:
        spare = WIDTH - sum(minimum)
        extra = [n - m for n, m in zip(natural, minimum)]
        widths = [m + spare * e / sum(extra) for m, e in zip(minimum, extra)]
    widths = [int(w) for w in widths]
    widths[-1] = WIDTH - sum(widths[:-1])
    content = [[wrap(cell, w - 2 * PAD, i == 0) for cell, w in zip(row, widths)] for i, row in enumerate(rows)]
    heights = [24 + LINE * max(len(c) for c in row) for row in content]
    total = 70 + sum(heights) + 2
    desc = '。'.join('／'.join(''.join(t for t, _ in cell) for cell in row) for row in rows)
    root = ET.Element(f'{{{NS}}}svg', {'width': str(WIDTH + 2), 'height': str(total), 'viewBox': f'0 0 {WIDTH + 2} {total}',
                                       'role': 'img', 'aria-labelledby': 'title desc'})
    node(root, 'title', {'id': 'title'}, title)
    node(root, 'desc', {'id': 'desc'}, desc)
    node(root, 'style', text='text{font-family:"Noto Sans CJK JP",sans-serif;fill:#193247}.c{font-family:"Noto Sans Mono CJK JP",monospace;fill:#7a2e0e}')
    node(root, 'rect', {'width': str(WIDTH + 2), 'height': str(total), 'fill': 'white'})
    node(root, 'text', {'x': '20', 'y': '42', 'font-size': '26', 'font-weight': '700'}, title)
    y = 62
    for i, (row, height) in enumerate(zip(content, heights)):
        x = 1
        for cell, w in zip(row, widths):
            fill = '#e8f2f5' if i == 0 else ('white' if i % 2 else '#f5f8fb')
            node(root, 'rect', {'x': str(x), 'y': str(y), 'width': str(w), 'height': str(height), 'fill': fill,
                                'stroke': '#bdcdd9', 'stroke-width': '1.5'})
            for j, line in enumerate(cell):
                t = node(root, 'text', {'x': str(x + PAD), 'y': str(y + 12 + LINE * j + 26), 'font-size': str(SIZE),
                                        'font-weight': '700' if i == 0 else '400', '{http://www.w3.org/XML/1998/namespace}space': 'preserve'})
                for text, code in line:
                    node(t, 'tspan', {'class': 'c'} if code else {}, text)
            x += w
        y += height
    svg = source.with_suffix('.svg')
    ET.ElementTree(root).write(svg, encoding='utf-8', xml_declaration=True)
    subprocess.run(['rsvg-convert', '-w', str(2 * (WIDTH + 2)), '-o', str(source.with_suffix('.png')), str(svg)], check=True)


def alt_text(heading, header):
    cols = '・'.join(re.sub(r'[`\[\]*]', '', c.strip()) for c in split_cells(header.strip()[1:-1]))
    head = re.sub(r'[`\[\]*]', '', heading)
    return f'{head}の表（列：{cols}）'


def extract(root):
    directory = root / 'materials/figures/tables'
    directory.mkdir(parents=True, exist_ok=True)
    book = root / 'materials/textbook.md'
    lines = book.read_text(encoding='utf-8').splitlines(keepends=True)
    existing = sorted(directory.glob('table-*.md'))
    count = len(existing)
    out, i, heading, fence = [], 0, '', None
    made = []
    while i < len(lines):
        line = lines[i]
        m = re.match(r'^(```|~~~)', line)
        if m:
            fence = None if fence == m.group(1) else (fence or m.group(1))
        if fence is None and line.startswith('#'):
            heading = re.sub(r'^\d+(\.\d+)*\.?\s*', '', line.lstrip('#').strip())
        is_table = (fence is None and line.startswith('|') and i + 1 < len(lines)
                    and re.match(r'^\|[ :|\-]+$', lines[i + 1].strip()))
        if not is_table:
            out.append(line)
            i += 1
            continue
        rows = []
        while i < len(lines) and lines[i].startswith('|'):
            rows.append(lines[i])
            i += 1
        count += 1
        source = directory / f'table-{count:02}.md'
        source.write_text('# ' + heading + '\n\n' + ''.join(rows), encoding='utf-8')
        made.append(source)
        out.append(f'![{alt_text(heading, rows[0])}](figures/tables/table-{count:02}.png)\n')
    book.write_text(''.join(out), encoding='utf-8')
    return made


def main():
    p = argparse.ArgumentParser()
    p.add_argument('lesson', type=int)
    p.add_argument('--rerender', action='store_true')
    args = p.parse_args()
    root = next((BASE / 'lectures').glob(f'{args.lesson:02}-*'))
    sources = sorted((root / 'materials/figures/tables').glob('table-*.md')) if args.rerender else extract(root)
    for source in sources:
        render(source)
    print(f'Lesson {args.lesson}: {len(sources)} tables rendered.')


if __name__ == '__main__':
    main()
