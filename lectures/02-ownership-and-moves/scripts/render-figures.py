from pathlib import Path
from xml.etree.ElementTree import Element, SubElement, ElementTree

DEST=Path(__file__).resolve().parent.parent / 'materials' / 'figures'
DEST.mkdir(parents=True,exist_ok=True)
NS='http://www.w3.org/2000/svg'
INK='#193247'; MUTED='#445d70'; LINE='#647b8e'; TEAL='#006c68'; ORANGE='#9a470d'
class Figure:
    def __init__(self,name,w,h,title,desc):
        self.name=name
        self.root=Element('svg',{'xmlns':NS,'width':str(w),'height':str(h),'viewBox':f'0 0 {w} {h}','role':'img','aria-labelledby':'title desc','lang':'ja'})
        SubElement(self.root,'title',{'id':'title'}).text=title
        SubElement(self.root,'desc',{'id':'desc'}).text=desc
        defs=SubElement(self.root,'defs')
        marker=SubElement(defs,'marker',{'id':'arrow','viewBox':'0 0 10 10','refX':'9','refY':'5','markerWidth':'8','markerHeight':'8','orient':'auto-start-reverse'})
        SubElement(marker,'path',{'d':'M 0 0 L 10 5 L 0 10 z','fill':LINE})
        SubElement(self.root,'style').text='text { font-family: "Noto Sans CJK JP", "Hiragino Sans", "Yu Gothic", sans-serif; fill: '+INK+'; } .code { font-family: "DejaVu Sans Mono", "Menlo", monospace; }'
        self.rect(0,0,w,h,fill='#ffffff',stroke='none',r=0)
        self.text(36,49,title,size=29,weight='700')
    def rect(self,x,y,w,h,fill='#f2f6fa',stroke='#c5d3df',r=14):
        return SubElement(self.root,'rect',{'x':str(x),'y':str(y),'width':str(w),'height':str(h),'rx':str(r),'fill':fill,'stroke':stroke,'stroke-width':'1.5'})
    def text(self,x,y,value,size=21,weight='400',color=INK,anchor='start',code=False):
        attrs={'x':str(x),'y':str(y),'font-size':str(size),'font-weight':weight,'text-anchor':anchor,'style':f'fill:{color}'}
        if code: attrs['class']='code'
        SubElement(self.root,'text',attrs).text=value
    def box(self,x,y,w,h,title,lines=(),fill='#f2f6fa',stroke='#c5d3df',code=False):
        self.rect(x,y,w,h,fill,stroke)
        self.text(x+w/2,y+36,title,22,'700',anchor='middle',code=code)
        for i,line in enumerate(lines):self.text(x+w/2,y+67+i*28,line,18,anchor='middle',color=MUTED)
    def path(self,d,arrow=True):
        attrs={'d':d,'fill':'none','stroke':LINE,'stroke-width':'2.5','stroke-linejoin':'round'}
        if arrow: attrs['marker-end']='url(#arrow)'
        SubElement(self.root,'path',attrs)
    def save(self):
        ElementTree(self.root).write(DEST/self.name,encoding='utf-8',xml_declaration=True)


def main():
    f=Figure('scope-and-drop.svg',1100,730,'スコープ終了：値を外へ渡したかを確認する','左は内側のStringを移さずブロック終了で破棄。右は末尾式で外へ渡し、外側のrecordが保持を続ける。通常の実行の例。')
    f.text(35,85,'値を作った場所だけでなく、その後の所有者を追います。',20,color=MUTED)
    f.box(35,120,490,115,'外へ渡さない',('内側で temporary を作る','内側で読む・表示する'))
    f.box(575,120,490,115,'末尾式で外へ渡す',('内側で temporary を作る','末尾式 temporary で返す'))
    f.path('M280 235 V285');f.path('M820 235 V285')
    f.box(35,285,490,110,'内側のブロックが終わる',('temporary が所有している',))
    f.box(575,285,490,110,'外側の record が受け取る',('内側の名前は終わり、値は外へ移る',),fill='#eaf6f2',stroke='#94bdb4')
    f.path('M280 395 V445');f.path('M820 395 V445')
    f.box(35,445,490,115,'Stringを破棄する',('通常はバッファの資源を解放','全バイトを消去する意味ではない'))
    f.box(575,445,490,115,'外側で値を使い続ける',('外側で読む・さらに別の場所へ渡す','保持している側の終了を追う'),fill='#eaf6f2',stroke='#94bdb4')
    f.text(35,627,'所有する値を返せば、作成したブロックの外でも保持できます。',22,weight='700')
    f.text(35,680,'概念図です。実際のメモリ配置や破棄の内部処理を計測したものではありません。',18,color=MUTED);f.save()

    f=Figure('move-and-clone.svg',1100,750,'StringのムーブとClone：内容は二つに増えるか','ムーブは所有者を変える。StringのCloneは内容を独立して複製し、両方を使用できる。配置は概念図。')
    f.text(35,85,'最初の内容は "INFO"。左右はそれぞれ独立した例です。',20,color=MUTED)
    f.box(35,120,490,115,'let destination = source;',('ムーブ：文字列内容の全複製は不要',))
    f.box(575,120,490,115,'let working = original.clone();',('StringのClone：内容を独立して複製',))
    f.box(55,280,200,105,'source',('元の値は使えない',),fill='#fff2e8',stroke='#d4ac89')
    f.box(55,430,200,105,'destination',('現在の所有者',),fill='#eaf6f2',stroke='#94bdb4')
    f.path('M255 482 H320');f.box(335,430,165,105,'"INFO"',('文字列内容',),fill='#eaf6f2',stroke='#94bdb4')
    f.box(595,280,190,105,'original',('元の所有値',),fill='#eaf6f2',stroke='#94bdb4');f.path('M785 332 H845');f.box(860,280,180,105,'"INFO"',('元の内容',))
    f.box(595,430,190,105,'working',('別の所有値',),fill='#eaf6f2',stroke='#94bdb4');f.path('M785 482 H845');f.box(860,430,180,105,'"INFO"',('複製した内容',))
    f.text(55,587,'保持する側が変わる',23,weight='700');f.text(595,587,'両方を独立して変更できる',23,weight='700')
    f.text(35,651,'右はStringの説明です。Clone全般が、常に深い複製になるわけではありません。',19,color=MUTED)
    f.text(35,705,'名前と内容の箱は概念図です。特定のアドレスや物理配置を示していません。',19,color=MUTED);f.save()

    f=Figure('function-ownership-flow.svg',1100,680,'関数の入口と出口：Stringの所有権を渡す','rawから引数recordへ移し、加工後に末尾式で返し、呼び出し元のmarkedが受け取る。元のrawは自動復活しない。')
    f.text(35,90,'mark_record(mut record: String) -> String',24,code=True)
    f.box(35,145,300,120,'呼び出し前：raw',('Stringを保持する','内容は "INFO"'),fill='#eaf6f2',stroke='#94bdb4')
    f.box(400,145,300,120,'関数内：record',('所有する値を受け取る','push_strで内容を加工'),fill='#eaf6f2',stroke='#94bdb4')
    f.box(765,145,300,120,'呼び出し後：marked',('戻り値を受け取る','加工後のStringを保持'),fill='#eaf6f2',stroke='#94bdb4')
    f.path('M335 205 H395');f.path('M700 205 H760')
    f.text(328,304,'引数で渡す',18);f.text(698,304,'戻り値で渡す',18)
    f.box(35,355,300,120,'移動後のraw',('元の値はもう使えない','mutを付けても戻らない'))
    f.box(400,355,300,120,'関数末尾の record',('セミコロンなしで返す','返した値の所有権は外へ'))
    f.box(765,355,300,120,'let marked = ...',('元のrawに自動で戻らない','結果を明示的に受け取る'))
    f.text(35,551,'加工前のバイト数も必要なら、加工へ渡す前に len() で取得します。',22,weight='700')
    f.text(35,610,'len()は所有権を奪わずに読みます。メソッド呼び出しが、すべてムーブするわけではありません。',18,color=MUTED);f.save()

    f=Figure('ownership-design-choices.svg',1100,760,'cloneを足す前に：後で何が必要かを決める','要求と設計の対応。元の値が不要ならムーブ、加工後だけ必要なら返す、独立した原文と結果ならStringのclone、読むだけなら借用。')
    f.text(35,86,'排他的な条件分岐ではなく、必要な結果と受け渡し方の比較です。',20,color=MUTED)
    entries=[('元の値を後で使わない','所有権を移す（ムーブ）','受け取った側が保持する'),('加工後の値だけ使いたい','戻り値として返して受け取る','元のStringの複製は不要'),('独立した原文と結果が必要','Stringをcloneして加工する','二つの内容を別々に保持する'),('所有せず、読むだけでよい','借用を検討する（第3回）','所有者は呼び出し元に残す')]
    for i,(need,action,note) in enumerate(entries):
        y=120+i*140
        f.box(35,y,470,110,need,(note,));f.path(f'M505 {y+55} H565');f.box(575,y,490,110,action,fill='#eaf6f2',stroke='#94bdb4')
    f.text(35,725,'コストや速度は別途測定が必要です。今回の図は設計上の判断を説明します。',19,color=MUTED);f.save()
    import subprocess
    for path in DEST.glob('*.svg'):
        subprocess.run(['rsvg-convert','-w','2200','-o',str(path.with_suffix('.png')),str(path)],check=True)
    print('Generated 4 PNG diagrams and editable SVG originals.')

if __name__=='__main__':main()
