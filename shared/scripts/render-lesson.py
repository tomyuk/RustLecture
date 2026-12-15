#!/usr/bin/env python3
"""Render a lesson's editable diagram specs as PNG/SVG.

Tables stay inline Markdown in textbook.md (searchable, diffable, screen-reader friendly).

Usage: python3 shared/scripts/render-lesson.py 3
Requires Pillow, fc-match, rsvg-convert, Japanese fonts.
"""
from pathlib import Path
from xml.etree import ElementTree as ET
import argparse,html,json,re,subprocess
from PIL import ImageFont,Image
BASE=Path(__file__).resolve().parents[2]
NS='http://www.w3.org/2000/svg'
ET.register_namespace('',NS)
def node(parent,tag,attrs=None,text=None):
    item=ET.SubElement(parent,f'{{{NS}}}{tag}',attrs or {});item.text=text;return item

def face(size,bold=False):
    query='sans:lang=ja'+(':weight=bold' if bold else '')
    font=subprocess.run(['fc-match','-f','%{file}',query],capture_output=True,text=True,check=True).stdout
    return ImageFont.truetype(font,size)
F=face(24);B=face(24,True)
def wrap(value,width,font=F):
    lines=[];current=''
    for char in value:
        if current and font.getlength(current+char)>width:lines.append(current);current=''
        current+=char
    lines.append(current);assert ''.join(lines)==value;return lines
class Canvas:
    def __init__(self,title,desc,width=1100,height=800):
        self.root=ET.Element(f'{{{NS}}}svg',{'width':str(width),'height':str(height),'viewBox':f'0 0 {width} {height}','role':'img','aria-labelledby':'title desc'})
        node(self.root,'title',{'id':'title'},title);node(self.root,'desc',{'id':'desc'},desc)
        node(self.root,'style',text='text{font-family:"Hiragino Sans","Noto Sans CJK JP",sans-serif;fill:#193247}')
        defs=node(self.root,'defs');marker=node(defs,'marker',{'id':'arrow','viewBox':'0 0 10 10','refX':'9','refY':'5','markerWidth':'7','markerHeight':'7','orient':'auto'})
        node(marker,'path',{'d':'M0 0 L10 5 L0 10 Z','fill':'#60798d'})
        node(self.root,'rect',{'width':str(width),'height':str(height),'fill':'white'});self.text(32,47,title,28,True)
    def rect(self,x,y,w,h,fill='#f2f6fa',stroke='#bdcdd9'):
        node(self.root,'rect',{'x':str(x),'y':str(y),'width':str(w),'height':str(h),'rx':'12','fill':fill,'stroke':stroke,'stroke-width':'1.5'})
    def text(self,x,y,value,size=24,bold=False,color='#193247'):
        node(self.root,'text',{'x':str(x),'y':str(y),'font-size':str(size),'font-weight':'700' if bold else '400','style':'fill:'+color},value)
    def arrow(self,d):node(self.root,'path',{'d':d,'fill':'none','stroke':'#60798d','stroke-width':'2.5','marker-end':'url(#arrow)'})
    def box(self,x,y,w,h,title,body,green=False):
        self.rect(x,y,w,h,'#eaf6f2' if green else '#f2f6fa')
        for i,line in enumerate(wrap(title,w-40,B)):self.text(x+20,y+38+i*32,line,24,True)
        for i,line in enumerate(wrap(body,w-40)):self.text(x+20,y+83+i*34,line,24)
    def save(self,path,width):
        ET.ElementTree(self.root).write(path,encoding='utf-8',xml_declaration=True)
        subprocess.run(['rsvg-convert','-w',str(width),'-o',str(path.with_suffix('.png')),str(path)],check=True)

def diagrams(root):
    folder=root/'materials/figures'
    specs=json.loads((folder/'figure-specs.json').read_text())
    flows={'borrow-period','lifetime-contract','input-boundary','result-flow','strict-policy','sink-boundary','error-preserved','pipeline','stable-output','module-boundaries','drain-before-return','future-runtime','never-flow','requirements-contract','prototype-production','evidence-chain'}
    for name,title,entries in specs:
        desc=title+'。'+'。'.join(a+'：'+b for a,b in entries)
        c=Canvas(title,desc)
        if name=='mdes-cycle':
            positions=[(70,135),(610,135),(610,440),(70,440)]
            for (x,y),(head,body) in zip(positions,entries):c.box(x,y,420,145,head,body,green=head=='Sustain')
            c.arrow('M490 205 H600')
            c.arrow('M820 280 V430')
            c.arrow('M610 510 H500')
            c.arrow('M70 510 H35 V205 H60')
            c.text(130,662,'Sustainの観察を、次の問題定義へ戻す',24,True)
        elif name=='independent-verification':
            c.box(310,110,480,120,'要求と受け入れ条件','元の問題と保存する意味',True)
            c.arrow('M430 230 V285 H285 V330')
            c.arrow('M670 230 V285 H815 V330')
            c.box(55,330,460,135,'実装候補','AIや人が変更案を作る')
            c.box(585,330,460,135,'独立したテスト','実装の出力を正解へコピーしない')
            c.arrow('M285 465 V520 H550 V565')
            c.arrow('M815 465 V520 H550 V565')
            c.box(210,565,680,125,'契約へ照合する','差分・反例・未確認条件から採否を判断',True)
        elif name=='work-release':
            for x,(head,body) in zip([35,400,765],entries):c.box(x,250,300,160,head,body)
            c.arrow('M335 325 H390');c.arrow('M700 325 H755')
            c.text(325,205,'作業PR',22);c.text(690,205,'Release PR',22)
            c.box(130,500,840,135,'二つの審査と、対象版の検証を分ける','直接変更や、作業Branchからmainへの直接統合はしない。',True)
        elif name=='result-flow':
            c.box(290,120,520,130,'Resultを受け取る','成功の値と、失敗を分けて扱う')
            c.arrow('M430 250 V300 H285 V355')
            c.arrow('M670 250 V300 H815 V355')
            c.box(50,355,470,150,'Ok(value)','値を使って、次の処理へ進む',True)
            c.box(580,355,470,150,'Err(error)','変換して、現在の関数から返す')
            c.box(150,575,800,115,'?は、成功と失敗を分ける','Errを表示して正常処理を続ける命令ではない')
        elif name=='worker-results':
            c.box(290,100,520,115,'scope の中で各パスを渡す','パスは借用のまま。複製しない',True)
            for x,label in [(35,'ファイルA'),(400,'ファイルB'),(765,'ファイルC')]:
                c.arrow(f'M550 215 V255 H{x+150} V300')
                c.box(x,300,300,150,label,'読取・解析を独立して進める')
                c.arrow(f'M{x+150} 450 V510 H550 V555')
            c.box(290,555,520,115,'入力順に全ハンドルをjoin','collect で結果か最初の失敗を返す',True)
        elif name=='overlap-waits':
            c.text(40,105,'待機時間を表す模式図です。実時間の速度測定ではありません。',21)
            c.text(70,190,'タスク0',24,True);c.text(70,370,'タスク1',24,True)
            c.rect(240,145,360,90,'#eaf6f2');c.text(260,200,'10ms待機 → 値3')
            c.rect(240,325,720,90,'#e8f0fa');c.text(260,380,'20ms待機 → 値5')
            for x,label in [(240,'0ms'),(600,'10ms'),(960,'20ms')]:
                c.text(x-20,470,label,22)
            c.arrow('M240 435 H1000')
            c.box(150,545,800,135,'二つを先に登録して、待機を重ねる','結果の位置はインデックスで復元する。CPU並列化の保証ではない。',True)
        else:
            flow=name in flows
            c.text(40,94,'処理・参照の関係を追う' if flow else 'それぞれの意味・選択肢を比較する',22,color='#445d70')
            for i,(head,body) in enumerate(entries):
                y=130+i*185;c.box(70,y,960,140,head,body,green=i==2)
                if flow and i<2:c.arrow(f'M550 {y+140} V{y+177}')
        c.text(35,755,'概念と契約を示す図です。具体的なメモリアドレスや実測性能ではありません。',19,color='#445d70')
        c.save(folder/(name+'.svg'),2200)

def clean(value):return html.unescape(re.sub(r'\[([^\]]+)\]\([^)]+\)',r'\1',value).replace('`',''))
def tables(root):
    directory=root/'materials/figures/tables';directory.mkdir(parents=True,exist_ok=True)
    book=root/'materials/textbook.md';text=book.read_text()
    if re.search(r'^\|',text,re.M):
        lines=text.splitlines(keepends=True);out=[];i=0;heading='';count=0
        while i<len(lines):
            if lines[i].startswith('#'):heading=lines[i].lstrip('#').strip()
            is_table=lines[i].startswith('|') and i+1<len(lines) and re.match(r'^\|[ :|\-]+$',lines[i+1].strip())
            if not is_table:out.append(lines[i]);i+=1;continue
            rows=[];count+=1
            while i<len(lines) and lines[i].startswith('|'):rows.append(lines[i]);i+=1
            (directory/f'table-{count:02}.md').write_text('# '+heading+'\n\n'+''.join(rows))
            out.append(f'![{heading}の表](figures/tables/table-{count:02}.png)\n\n[表のテキスト版](figures/tables/table-{count:02}.md)\n')
        new=''.join(out)
    else:new=text
    for source in sorted(directory.glob('table-*.md')):
        lines=source.read_text().splitlines();title=lines[0].removeprefix('# ')
        raw=[line for line in lines if line.startswith('|')]
        cells=[[clean(cell.strip()) for cell in line.strip().strip('|').split('|')] for i,line in enumerate(raw) if i!=1]
        cols=len(cells[0]);assert all(len(row)==cols for row in cells),(source,cells)
        weights=[.31,.69] if cols==2 else [.30,.48,.22]
        widths=[int(1398*w) for w in weights];widths[-1]=1398-sum(widths[:-1])
        content=[[wrap(cell,w-40,B if i==0 else F) for cell,w in zip(row,widths)] for i,row in enumerate(cells)]
        heights=[40+36*max(map(len,row)) for row in content]
        c=Canvas(title,'。'.join('／'.join(row) for row in cells),1400,95+sum(heights))
        y=90
        for i,(row,height) in enumerate(zip(content,heights)):
            x=1
            for cell,w in zip(row,widths):
                c.rect(x,y,w,height,'#e8f2f5' if i==0 else ('white' if i%2 else '#f5f8fb'))
                for j,line in enumerate(cell):c.text(x+20,y+45+j*36,line,24,i==0)
                x+=w
            y+=height
        c.save(source.with_suffix('.svg'),2800)
    book.write_text(new)

def main():
    p=argparse.ArgumentParser();p.add_argument('lesson',type=int);args=p.parse_args()
    root=next((BASE/'lectures').glob(f'{args.lesson:02}-*'))
    diagrams(root)
    for path in (root/'materials/figures').rglob('*.png'):
        with Image.open(path) as image:image.verify()
    print(f'Lesson {args.lesson}: diagrams generated.')
if __name__=='__main__':main()
