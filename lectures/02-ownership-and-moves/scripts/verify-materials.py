#!/usr/bin/env python3
"""Verify lesson-two distribution, including intentional failures.

After implementing starter, use ordinary Cargo checks instead of this baseline check.
Optional --report PATH writes the compact machine-readable report.
"""
from pathlib import Path
from xml.etree import ElementTree as ET
import argparse
import json
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent

def run(command, cwd=ROOT):
    return subprocess.run(command, cwd=cwd, text=True, capture_output=True, timeout=120)

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--report',type=Path)
    args=parser.parse_args()
    reports=[]
    def record(name,passed,detail=''):
        item={'name':name,'passed':bool(passed)}
        if detail:item['detail']=detail
        reports.append(item)
    for package in ['examples/demo','exercises/starter','solutions/reference']:
        for command in [
            ['cargo','fmt','--all','--','--check'],
            ['cargo','check','--offline','--locked','--all-targets'],
            ['cargo','test','--offline','--locked'],
            ['cargo','clippy','--offline','--locked','--all-targets','--','-D','warnings'],
        ]:
            result=run(command,ROOT/package);output=result.stdout+result.stderr
            red=package=='exercises/starter' and command[1]=='test'
            passed=(result.returncode==101 and '0 passed; 6 failed; 4 ignored' in output
                    and output.count('not yet implemented:')==6) if red else result.returncode==0
            record(package+': '+command[1],passed,'Expected starter failure: 6 failed, 4 ignored.' if red and passed else (output if not passed else ''))
    expected={
        'scope':'outer: begin\ninner: INFO boot\nouter: end\n',
        'moves':'before: INFO boot\nafter: INFO boot [checked]\n',
        'function_flow':'marked=記録 [checked]\noriginal_bytes=6\n',
        'copy_clone':'count=3 copied=4\noriginal=INFO\nmarked=INFO [checked]\n',
    }
    for name,stdout in expected.items():
        result=run(['cargo','run','--quiet','--offline','--locked','--bin',name],ROOT/'examples/demo')
        record('output: '+name,result.returncode==0 and result.stdout==stdout,result.stderr if result.returncode else '')
    result=run(['cargo','run','--quiet','--offline','--locked'],ROOT/'solutions/reference')
    record('output: reference',result.returncode==0 and result.stdout=='marked=記録 [checked] original_bytes=6\noriginal=INFO marked=INFO [checked]\n')
    with tempfile.TemporaryDirectory(prefix='lecture02-verify-') as tmp:
        scratch=Path(tmp)
        for source in sorted((ROOT/'examples/diagnostics').glob('*.rs')):
            result=run(['rustc','--edition=2024','--error-format=json','--out-dir',tmp,str(source)])
            codes=[]
            for line in result.stderr.splitlines():
                item=json.loads(line)
                if item.get('code'):codes.append(item['code']['code'])
            record('diagnostic: '+source.name,result.returncode!=0 and 'E0382' in codes)
        for docname in ['textbook.md','../solutions/README.md']:
            doc=ROOT/'materials'/docname
            for number,(tag,code) in enumerate(re.findall(r'```(rust[^\n]*)\n(.*?)```',doc.read_text(),re.S),1):
                if 'fragment' in tag:
                    lib=(ROOT/'solutions/reference/src/lib.rs').read_text()
                    code=lib+'\nfn main(){\n'+code+'\n}'
                source=scratch/f'snippet_{number}.rs';binary=scratch/f'snippet_{number}'
                source.write_text(code)
                result=run(['rustc','--edition=2024',str(source),'-o',str(binary)])
                if 'compile_fail' in tag:
                    passed=result.returncode!=0 and 'E0382' in result.stderr
                else:
                    passed=result.returncode==0
                    if passed:passed=run([str(binary)]).returncode==0
                record(f'{doc.name}: snippet {number}',passed,result.stderr if not passed else '')
    missing=[]
    for doc in ROOT.rglob('*.md'):
        if 'target' in doc.parts:continue
        for target in re.findall(r'\]\(([^)]+)\)',doc.read_text()):
            if '://' in target or target.startswith('#'):continue
            if not (doc.parent/target.split('#')[0]).exists():missing.append(str(doc.relative_to(ROOT))+': '+target)
    record('Markdown links',not missing,'; '.join(missing))
    textbook=(ROOT/'materials/textbook.md').read_text()
    table_sources=sorted((ROOT/'materials/figures/tables').glob('table-*.md'))
    table_ok=len(table_sources)==7 and not re.search(r'^\|',textbook,re.M)
    image_count=0
    for source in table_sources:
        rows=[line for line in source.read_text().splitlines() if line.startswith('|')]
        cells=[[re.sub(r'\[([^\]]+)\]\([^)]+\)',r'\1',cell.strip()).replace('`','')
                for cell in line.strip().strip('|').split('|')] for i,line in enumerate(rows) if i!=1]
        svg=ET.parse(source.with_suffix('.svg')).getroot()
        desc=svg.find('{http://www.w3.org/2000/svg}desc').text
        table_ok=table_ok and desc=='。'.join('／'.join(row) for row in cells)
        table_ok=table_ok and f'figures/tables/{source.stem}.png' in textbook
    record('Table content and 7 PNG references',table_ok)
    # Verify PNG headers without adding image libraries to Rust-only verification requirements.
    import struct
    for png in (ROOT/'materials/figures').rglob('*.png'):
        data=png.read_bytes();width,height=struct.unpack('>II',data[16:24])
        if data[:8]!=b'\x89PNG\r\n\x1a\n' or width<=0 or height<=0:raise ValueError(str(png))
        image_count+=1
    record('PNG files',image_count==12,f'{image_count} PNG files: 5 diagrams and 7 tables.')
    report={'passed':all(item['passed'] for item in reports),'checks':len(reports),'reports':reports}
    if args.report:
        args.report.parent.mkdir(parents=True,exist_ok=True)
        args.report.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(report,ensure_ascii=False,indent=2))
    return 0 if report['passed'] else 1

if __name__=='__main__':raise SystemExit(main())
