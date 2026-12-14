#!/usr/bin/env python3
"""Verify a lesson's initial distribution, including expected test failures.

Usage: python3 shared/scripts/verify-lesson.py 3 [--report path]
Runs offline: fetch the pinned dependencies first when using a fresh machine.
"""
from pathlib import Path
from xml.etree import ElementTree as ET
import argparse,html,json,re,struct,subprocess,tempfile
BASE=Path(__file__).resolve().parents[2]
def run(command,cwd=BASE):return subprocess.run(command,cwd=cwd,text=True,capture_output=True,timeout=180)
def main():
    p=argparse.ArgumentParser();p.add_argument('lesson',type=int);p.add_argument('--report',type=Path);args=p.parse_args();n=args.lesson
    root=next((BASE/'lectures').glob(f'{n:02}-*'));checks=[]
    def record(name,ok,detail=''):
        item={'name':name,'passed':bool(ok)}
        if detail:item['detail']=detail
        checks.append(item)
    for folder in ['examples/demo','exercises/starter','solutions/reference']:
        for cmd in [['cargo','fmt','--all','--','--check'],['cargo','check','--offline','--locked','--all-targets'],['cargo','test','--offline','--locked'],['cargo','clippy','--offline','--locked','--all-targets','--','-D','warnings']]:
            r=run(cmd,root/folder);out=r.stdout+r.stderr;red=folder=='exercises/starter' and cmd[1]=='test'
            pattern='1 passed; 5 failed; 4 ignored' if n==8 else '0 passed; 6 failed; 4 ignored'
            passed=r.returncode==101 and pattern in out if red else r.returncode==0
            record(folder+':'+cmd[1],passed,out if not passed else ('Expected initial failure: '+pattern if red else ''))
    example=json.loads((root/'examples/expected-output.json').read_text())
    for folder in ['examples/demo','solutions/reference']:
        cmd=['cargo','run','--quiet','--offline','--locked','--manifest-path',str(root/folder/'Cargo.toml')]
        if example['arguments']:cmd+=['--',*example['arguments']]
        r=run(cmd);record(folder+':stdout',r.returncode==0 and r.stdout==example['stdout'],r.stdout+r.stderr if r.returncode else '')
    with tempfile.TemporaryDirectory(prefix=f'lecture{n:02}-checks-') as tmp:
        scratch=Path(tmp)
        if n in [8,9]:
            cmd=['cargo','run','--quiet','--offline','--locked','--manifest-path',str(root/'solutions/reference/Cargo.toml'),'--',str(scratch/'absent.log')]
            r=run(cmd);record('CLI missing input exit1',r.returncode==1 and not r.stdout and bool(r.stderr))
        expected=json.loads((root/'examples/diagnostics/expected.json').read_text())
        for name,error in expected.items():
            r=run(['rustc','--edition=2024','--out-dir',tmp,str(root/'examples/diagnostics'/name)])
            record('diagnostic:'+name,r.returncode!=0 and error in r.stderr)
        book=(root/'materials/textbook.md').read_text()
        snippets=re.findall(r'<!-- standalone -->\s*```rust\n(.*?)```',book,re.S)
        for i,code in enumerate(snippets,1):
            source=scratch/f'example{i}.rs';exe=scratch/f'example{i}';source.write_text(code)
            r=run(['rustc','--edition=2024',str(source),'-o',str(exe)])
            passed=r.returncode==0
            if passed:passed=run([str(exe)]).returncode==0
            record('standalone example '+str(i),passed,r.stderr if not passed else '')
        for source in (root/'solutions/reference/src').glob('*.rs'):
            record('textbook source:'+source.name,source.read_text().strip() in book)
        tests=root/'solutions/reference/tests/requirements.rs'
        record('textbook tests match',tests.read_text().strip() in book)
    bad=[];count=0
    for doc in root.rglob('*.md'):
        if 'target' in doc.parts:continue
        for target in re.findall(r'\]\(([^)]+)\)',doc.read_text()):
            if '://' in target or target.startswith('#'):continue
            count+=1
            if not (doc.parent/target.split('#')[0]).exists():bad.append(str(doc.relative_to(root))+':'+target)
    record('Markdown links',not bad,'; '.join(bad) if bad else f'{count} local references')
    book=(root/'materials/textbook.md').read_text();record('PNG tables replace all Markdown tables',not re.search(r'^\|',book,re.M))
    image_count=0
    for image in (root/'materials/figures').rglob('*.png'):
        data=image.read_bytes();w,h=struct.unpack('>II',data[16:24]);record('PNG:'+image.name,data[:8]==b'\x89PNG\r\n\x1a\n' and w>0 and h>0);image_count+=1
    record('3 diagrams and 3 tables',image_count==6)
    for source in sorted((root/'materials/figures/tables').glob('*.md')):
        rows=[line for line in source.read_text().splitlines() if line.startswith('|')]
        cells=[[html.unescape(cell.strip().replace('`','')) for cell in line.strip().strip('|').split('|')] for i,line in enumerate(rows) if i!=1]
        desc=ET.parse(source.with_suffix('.svg')).getroot().find('{http://www.w3.org/2000/svg}desc').text
        record('table cells:'+source.stem,desc=='。'.join('／'.join(row) for row in cells))
    record('18 slide pages',len(re.findall(r'^## \d+\.',(root/'materials/slides.md').read_text(),re.M))==18)
    report={'lesson':n,'passed':all(c['passed'] for c in checks),'checks':len(checks),'results':checks}
    if args.report:args.report.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(report,ensure_ascii=False,indent=2))
    return 0 if report['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
