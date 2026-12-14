#!/usr/bin/env python3
"""Render lesson-one textbook tables as PNG; retain Markdown and SVG sources.

Requires Pillow, fontconfig (fc-match), and rsvg-convert.
Run from any directory. Reruns use the preserved Markdown tables.
"""
from pathlib import Path
from xml.etree import ElementTree as ET
import re
import subprocess
from PIL import Image, ImageFont

ROOT = Path(__file__).resolve().parent.parent
MATERIALS = ROOT / 'materials'
TABLES = MATERIALS / 'figures' / 'tables'
TEXTBOOK = MATERIALS / 'textbook.md'
WIDTH, PAD, SIZE, LINE = 1400, 20, 24, 36
WEIGHTS = [
    [.46, .16, .38], [.30, .40, .30], [.22, .38, .40],
    [.24, .32, .44], [.17, .44, .39], [.30, .30, .40],
    [.47, .30, .23], [.26, .08, .17, .17, .32], [.35, .65],
    [.43, .57], [.35, .35, .30], [.22, .18, .12, .14, .34],
    [.36, .64], [.20, .80], [.37, .63], [.50, .50],
]
NS = 'http://www.w3.org/2000/svg'
ET.register_namespace('', NS)

def font_path(query):
    return subprocess.run(['fc-match', '-f', '%{file}', query],
                          check=True, capture_output=True, text=True).stdout

FONT = ImageFont.truetype(font_path('sans:lang=ja'), SIZE)
BOLD = ImageFont.truetype(font_path('sans:lang=ja:weight=bold'), SIZE)

def plain(value):
    value = re.sub(r'\[([^\]]+)\]\([^)]+\)', r'\1', value)
    return value.replace('`', '')

def wrap(value, width, font):
    # Preserve characters, choosing line boundaries by actual font metrics.
    tokens = re.findall(r'[A-Za-z0-9_:/\.\-]+|.', value)
    lines, current = [], ''
    for token in tokens:
        if font.getlength(current + token) <= width:
            current += token
            continue
        if current:
            lines.append(current)
            current = ''
        for char in token:
            if current and font.getlength(current + char) > width:
                lines.append(current)
                current = ''
            current += char
    if current or not lines:
        lines.append(current)
    assert ''.join(lines) == value
    return lines

def node(parent, tag, attrs=None, text=None):
    item = ET.SubElement(parent, f'{{{NS}}}{tag}', attrs or {})
    item.text = text
    return item

def render(number, source):
    lines = source.read_text().splitlines()
    title = lines[0].removeprefix('# ')
    raw = [line for line in lines if line.startswith('|')]
    cells = [[plain(cell.strip()) for cell in line.strip().strip('|').split('|')]
             for i, line in enumerate(raw) if i != 1]
    weights = WEIGHTS[number - 1]
    assert all(len(row) == len(weights) for row in cells)
    widths = [int((WIDTH - 2) * w) for w in weights]
    widths[-1] = WIDTH - 2 - sum(widths[:-1])
    wrapped = [[wrap(cell, width - PAD * 2, BOLD if r == 0 else FONT)
                for cell, width in zip(row, widths)]
               for r, row in enumerate(cells)]
    heights = [max(len(cell) for cell in row) * LINE + PAD * 2 for row in wrapped]
    # Title is separate from the table header; line breaks also use font metrics.
    title_lines = wrap(title, WIDTH - PAD * 2, BOLD)
    top = 22 + len(title_lines) * LINE + 20
    height = top + sum(heights) + 2
    svg = ET.Element(f'{{{NS}}}svg', {
        'width': str(WIDTH), 'height': str(height),
        'viewBox': f'0 0 {WIDTH} {height}', 'role': 'img',
        'aria-labelledby': 'title desc',
    })
    node(svg, 'title', {'id': 'title'}, title)
    node(svg, 'desc', {'id': 'desc'}, '。'.join('／'.join(row) for row in cells))
    node(svg, 'style', text='text { font-family: "Hiragino Sans", "Noto Sans CJK JP", sans-serif; fill: #193247; }')
    node(svg, 'rect', {'width': str(WIDTH), 'height': str(height), 'fill': '#ffffff'})
    for i, line in enumerate(title_lines):
        node(svg, 'text', {'x': str(PAD), 'y': str(42 + i * LINE),
                           'font-size': str(SIZE), 'font-weight': '700'}, line)
    y = top
    for r, (row, row_height) in enumerate(zip(wrapped, heights)):
        x = 1
        for column, width in zip(row, widths):
            node(svg, 'rect', {'x': str(x), 'y': str(y), 'width': str(width),
                              'height': str(row_height), 'fill': '#e8f2f5' if r == 0 else ('#ffffff' if r % 2 else '#f5f8fb'),
                              'stroke': '#bdcdd9', 'stroke-width': '1'})
            for i, line in enumerate(column):
                assert FONT.getlength(line) <= width - PAD * 2 + 2
                node(svg, 'text', {'x': str(x + PAD), 'y': str(y + PAD + 25 + i * LINE),
                                   'font-size': str(SIZE), 'font-weight': '700' if r == 0 else '400'}, line)
            x += width
        y += row_height
    dest = TABLES / f'table-{number:02}.svg'
    ET.ElementTree(svg).write(dest, encoding='utf-8', xml_declaration=True)
    png = dest.with_suffix('.png')
    subprocess.run(['rsvg-convert', '-w', '2800', '-o', str(png), str(dest)], check=True)
    with Image.open(png) as image:
        image.verify()
    print(f'{png.name}: {len(cells)-1} rows; 2800 x {height*2}')

def main():
    TABLES.mkdir(parents=True, exist_ok=True)
    text = TEXTBOOK.read_text()
    if re.search(r'^\|', text, re.M):
        lines = text.splitlines(keepends=True)
        out, heading, count, i = [], '', 0, 0
        while i < len(lines):
            if lines[i].startswith('#'):
                heading = lines[i].lstrip('#').strip()
            if not lines[i].startswith('|'):
                out.append(lines[i])
                i += 1
                continue
            count += 1
            block = []
            while i < len(lines) and lines[i].startswith('|'):
                block.append(lines[i]); i += 1
            title = heading
            raw = ''.join(block)
            (TABLES / f'table-{count:02}.md').write_text(f'# {title}\n\n' + raw)
            out.append(f'![{title}の表](figures/tables/table-{count:02}.png)\n\n')
            out.append(f'[表のテキスト版](figures/tables/table-{count:02}.md)\n')
            # Keep official-source hyperlinks usable after image conversion.
            links = re.findall(r'\[([^\]]+)\]\((https?://[^)]+)\)', raw)
            if links:
                out.append('\n参照リンク：\n\n')
                out.extend(f'- [{label}]({url})\n' for label, url in links)
        assert count == len(WEIGHTS), count
        new_text = ''.join(out)
    else:
        new_text = text
    sources = sorted(TABLES.glob('table-*.md'))
    assert len(sources) == len(WEIGHTS)
    for number, source in enumerate(sources, 1):
        render(number, source)
    assert not re.search(r'^\|', new_text, re.M)
    TEXTBOOK.write_text(new_text)
    print(f'Replaced {len(sources)} textbook tables with PNG references.')

if __name__ == '__main__':
    main()
