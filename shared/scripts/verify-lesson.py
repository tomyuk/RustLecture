#!/usr/bin/env python3
"""Verify a lesson's initial distribution, including expected test failures.

Usage: python3 shared/scripts/verify-lesson.py 3 [--report path]
Runs offline: fetch the pinned dependencies first (`cargo fetch --locked` in each package) on a fresh machine.

Checks, in order:
- packages: fmt / check / test / clippy for demo, starter (expected Red) and reference;
- demo binaries: the default binary prints examples/expected-output.json, every src/bin/*.rs runs;
- diagnostics: every file in expected.json is rejected with its error code, and the file
  itself names that code in a comment so that readers can predict before compiling;
- textbook: every `<!-- standalone -->` Rust block compiles and runs; every
  `<!-- compare -->` Python / Ruby / Java block runs when that interpreter exists;
- textbook text: no boilerplate paragraphs, no table images, primary references present;
- style (warning only): density of defensive negations and imperative endings.
"""
from pathlib import Path
import argparse,json,os,re,shutil,struct,subprocess,tempfile
BASE=Path(__file__).resolve().parents[2]
BOILERPLATE=[
    'まず呼び出し元が用意する入力と、その所有・借用の形を確認します',
    '矢印や枠は処理または所有関係を説明するもので',
    'RustまたはTokioの公式資料',
    '値の持ち主、関数の契約、失敗を扱う場所を確認します',
]
STYLE=['ではありません','とは限りません','確認します','区別してください','してください']
# Defensive-negation and imperative markers per 1,000 characters. Lessons 1-2 (written earlier) measure about 2.0;
# revised lessons 3-13 aim at 1.0 or below. Exceeding it only produces a warning.
STYLE_LIMIT=1.0
# Expected result of `cargo test` in each starter's tests/requirements.rs. Lessons 3-10 grow one CLI (logsum):
# a starter is the previous lesson's reference plus this lesson's functions left as todo!(), so tests of earlier
# lessons pass and only this lesson's in-class tests fail. In lessons 4 and 8 one in-class test checks behaviour
# that the distributed code already has (the derived ordering of Level; clap's usage error).
STARTER_RED={4:'1 passed; 5 failed; 4 ignored',8:'1 passed; 5 failed; 4 ignored',
             # 11: three existing exit-code contracts already hold; 12/13: one contract test fails (AI bug / revised contract).
             11:'3 passed; 3 failed; 4 ignored',12:'5 passed; 1 failed; 4 ignored',13:'5 passed; 1 failed; 4 ignored'}
def run(command,cwd=BASE,timeout=180):return subprocess.run(command,cwd=cwd,text=True,capture_output=True,timeout=timeout)
def main():
    p=argparse.ArgumentParser();p.add_argument('lesson',type=int);p.add_argument('--report',type=Path);args=p.parse_args();n=args.lesson
    root=next((BASE/'lectures').glob(f'{n:02}-*'));checks=[];warnings=[]
    def record(name,ok,detail=''):
        item={'name':name,'passed':bool(ok)}
        if detail:item['detail']=detail
        checks.append(item)
    for folder in ['examples/demo','exercises/starter','solutions/reference']:
        for cmd in [['cargo','fmt','--all','--','--check'],['cargo','check','--offline','--locked','--all-targets'],['cargo','test','--offline','--locked'],['cargo','clippy','--offline','--locked','--all-targets','--','-D','warnings']]:
            r=run(cmd,root/folder);out=r.stdout+r.stderr;red=folder=='exercises/starter' and cmd[1]=='test'
            pattern=STARTER_RED.get(n,'0 passed; 6 failed; 4 ignored')
            passed=r.returncode==101 and pattern in out if red else r.returncode==0
            record(folder+':'+cmd[1],passed,out if not passed else ('Expected initial failure: '+pattern if red else ''))
    example=json.loads((root/'examples/expected-output.json').read_text())
    for folder in ['examples/demo','solutions/reference']:
        cmd=['cargo','run','--quiet','--offline','--locked','--manifest-path',str(root/folder/'Cargo.toml')]
        if example['arguments']:cmd+=['--',*example['arguments']]
        # exit_code defaults to 0; lessons 11-13 also show the --fail-on exit code 3.
        code=example.get('exit_code',0)
        r=run(cmd);record(folder+':stdout',r.returncode==code and r.stdout==example['stdout'],r.stdout+r.stderr if r.returncode!=code else '')
    bins=sorted((root/'examples/demo/src/bin').glob('*.rs'))
    for source in bins:
        r=run(['cargo','run','--quiet','--offline','--locked','--manifest-path',str(root/'examples/demo/Cargo.toml'),'--bin',source.stem])
        record('demo bin:'+source.stem,r.returncode==0,r.stdout+r.stderr if r.returncode else '')
    with tempfile.TemporaryDirectory(prefix=f'lecture{n:02}-checks-') as tmp:
        scratch=Path(tmp)
        if 5<=n<=10:
            cmd=['cargo','run','--quiet','--offline','--locked','--manifest-path',str(root/'solutions/reference/Cargo.toml'),'--',str(scratch/'absent.log')]
            r=run(cmd);record('CLI missing input exit1',r.returncode==1 and not r.stdout and bool(r.stderr))
        expected=json.loads((root/'examples/diagnostics/expected.json').read_text())
        for name,error in expected.items():
            path=root/'examples/diagnostics'/name
            r=run(['rustc','--edition=2024','--out-dir',tmp,str(path)])
            record('diagnostic:'+name,r.returncode!=0 and error in r.stderr,r.stderr if r.returncode==0 or error not in r.stderr else '')
            if n>=3:record('diagnostic names its code:'+name,f'error[{error}]' in path.read_text())
        book=(root/'materials/textbook.md').read_text()
        snippets=re.findall(r'<!-- standalone -->\s*```rust\n(.*?)```',book,re.S)
        for i,code in enumerate(snippets,1):
            source=scratch/f'example{i}.rs';exe=scratch/f'example{i}';source.write_text(code)
            r=run(['rustc','--edition=2024','-D','warnings',str(source),'-o',str(exe)])
            passed=r.returncode==0
            detail=r.stderr
            if passed:
                e=run([str(exe)]);passed=e.returncode==0;detail=e.stdout+e.stderr
            record('standalone example '+str(i),passed,detail if not passed else '')
        runners={'python':(['python3','-I'],'py'),'ruby':(['ruby'],'rb'),'java':(['java'],'java')}
        for i,(lang,code) in enumerate(re.findall(r'<!-- compare -->\s*```(python|ruby|java)\n(.*?)```',book,re.S),1):
            command,ext=runners[lang]
            if not shutil.which(command[0]):warnings.append(f'compare {i} ({lang}) skipped: {command[0]} not found');continue
            folder=scratch/f'compare{i}';folder.mkdir()
            source=folder/(f'Main.{ext}' if lang=='java' else f'compare.{ext}');source.write_text(code)
            r=run([*command,str(source)],cwd=folder,timeout=60)
            record(f'compare example {i} ({lang})',r.returncode==0,r.stdout+r.stderr if r.returncode else '')
    if n>=3:
        bad=[b for b in BOILERPLATE if b in book]
        record('no boilerplate paragraphs',not bad,'; '.join(bad))
        outside=re.sub(r'^(```|~~~).*?^\1',"",book,flags=re.S|re.M)
        sources=sorted((root/'materials/figures/tables').glob('table-*.md'))
        shown=re.findall(r'!\[([^\]]+)\]\(figures/tables/(table-\d+)\.png\)',book)
        ok=(not re.search(r'^\|',outside,re.M) and len(shown)==len(sources)
            and all((root/'materials/figures/tables'/(stem+'.png')).exists() and (root/'materials/figures/tables'/(stem+'.svg')).exists() for _,stem in shown)
            and {stem for _,stem in shown}=={s.stem for s in sources} and 'テキスト版' not in book)
        record('tables are images with Markdown sources, no text-version links',ok,f'{len(shown)} table images, {len(sources)} sources')
        refs=book.split('## 一次資料')[-1] if '## 一次資料' in book else ''
        count=len(re.findall(r'\]\(https://',refs))
        record('primary references (>=3)',count>=3,f'{count} links')
        record('diagnostics (>=3)',len(expected)>=3,f'{len(expected)} files')
        if 3<=n<=10:
            record('example code blocks in textbook (>=15)',len(re.findall(r'^```rust',book,re.M))>=15)
            record('demo binaries (>=3)',len(bins)>=3,f'{len(bins)} binaries')
            record('language comparison blocks',len(re.findall(r'<!-- compare -->',book))>=3)
        chars=len(book);density=sum(book.count(s) for s in STYLE)*1000/chars
        if density>STYLE_LIMIT:warnings.append(f'style: {density:.2f} markers per 1,000 characters (limit {STYLE_LIMIT})')
    bad=[];count=0
    for doc in root.rglob('*.md'):
        if 'target' in doc.parts:continue
        for target in re.findall(r'\]\(([^)]+)\)',doc.read_text()):
            if '://' in target or target.startswith('#'):continue
            count+=1
            if not (doc.parent/target.split('#')[0]).exists():bad.append(str(doc.relative_to(root))+':'+target)
    record('Markdown links',not bad,'; '.join(bad) if bad else f'{count} local references')
    image_count=0
    for image in (root/'materials/figures').rglob('*.png'):
        data=image.read_bytes();w,h=struct.unpack('>II',data[16:24]);record('PNG:'+image.name,data[:8]==b'\x89PNG\r\n\x1a\n' and w>0 and h>0);image_count+=1
    record('at least 3 diagrams',image_count>=3)
    # Design-task acceptance tests (M5) must compile against the starter's binary and fail there:
    # they describe behaviour the learner adds. Checked on a throwaway copy of the starter.
    acceptance=root/'exercises/design/acceptance.rs'
    if acceptance.exists():
        with tempfile.TemporaryDirectory() as tmp:
            copy=Path(tmp)/'starter'
            shutil.copytree(root/'exercises/starter',copy,ignore=shutil.ignore_patterns('target'))
            shutil.copy(acceptance,copy/'tests/design.rs')
            # A target dir of its own: sharing the starter's would bake this copy's paths into its test binaries.
            env_target=os.path.join(tempfile.gettempdir(),f'rustlecture-design-target-{n:02}')
            r=subprocess.run(['cargo','test','--locked','--offline','--test','design'],cwd=copy,text=True,capture_output=True,timeout=300,env={**os.environ,'CARGO_TARGET_DIR':env_target})
            out=r.stdout+r.stderr
            compiled='test result:' in out
            record('design acceptance compiles and is red on starter',compiled and r.returncode!=0,out[-2000:] if not compiled or r.returncode==0 else '')
        r=run(['rustfmt','--edition','2024','--check',str(acceptance)])
        record('design acceptance formatted',r.returncode==0,r.stdout+r.stderr)
    record('18 slide pages',len(re.findall(r'^## \d+\.',(root/'materials/slides.md').read_text(),re.M))==18)
    report={'lesson':n,'passed':all(c['passed'] for c in checks),'checks':len(checks),'warnings':warnings,'results':checks}
    if args.report:args.report.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(report,ensure_ascii=False,indent=2))
    return 0 if report['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
