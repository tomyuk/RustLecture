#!/usr/bin/env python3
"""Verify AI lessons, frozen contracts, synthetic regressions and CLI behavior."""
from pathlib import Path
import hashlib,json,subprocess,sys,tempfile
BASE=Path(__file__).resolve().parents[2]
def run(command,cwd=BASE):return subprocess.run(command,cwd=cwd,capture_output=True,text=True,timeout=180)
def main():
    checks=[]
    def record(name,ok,detail=''):checks.append({'name':name,'passed':bool(ok),'detail':detail})
    for n in [11,12,13]:
        root=next((BASE/'lectures').glob(f'{n:02}-*'));dest=root/'materials/validation-results.json'
        r=run([sys.executable,str(BASE/'shared/scripts/verify-lesson.py'),str(n),'--report',str(dest)])
        record(f'lesson {n} package/examples/artifacts',r.returncode==0,r.stdout+r.stderr if r.returncode else '')
        report=json.loads(dest.read_text());record(f'lesson {n} no hidden failures',report['passed'])
        contract=(root/'contracts/acceptance.rs.in').read_bytes();digest=hashlib.sha256(contract).hexdigest()
        record(f'lesson {n} frozen digest',digest==json.loads((root/'contracts/frozen.json').read_text())['sha256'])
        red=json.loads((root/'materials/red-evidence.json').read_text());record(f'lesson {n} historical Red observed',red['observed'] and red['returncode']==101)
        if n in [11,12]:
            with tempfile.TemporaryDirectory(prefix='rust-ai-cli-') as tmp:
                good=Path(tmp)/'good.log';bad=Path(tmp)/'bad.log';good.write_text('INFO|a\nWARN|b\nERROR|c\n');bad.write_text('INFO|a\nBROKEN\nWARN|b\n')
                cmd=['cargo','run','--quiet','--offline','--locked','--manifest-path',str(root/'solutions/reference/Cargo.toml'),'--']
                for label,args,code,stdout,stderr in [
                    ('legacy',[str(good)],0,'INFO=1 WARN=1 ERROR=1\n',''),
                    ('filtered',['--min-level','WARN',str(good)],0,'INFO=0 WARN=1 ERROR=1\n',''),
                    ('strict-invalid',['--min-level','WARN',str(bad)],1,'','line 2: missing delimiter\n'),
                    ('usage',[],2,'','usage: log-summary [--min-level INFO|WARN|ERROR] PATH\n'),
                ]:
                    r=run(cmd+args);record(f'lesson {n} CLI {label}',r.returncode==code and r.stdout==stdout and r.stderr==stderr,r.stdout+r.stderr if r.returncode!=code else '')
    root=next((BASE/'lectures').glob('12-*'));frozen=(root/'contracts/acceptance.rs.in').read_text()
    for tag,expected_pass in [('filter-first',False),('panic-on-invalid',False),('extra-clone',True)]:
        p=root/'examples/proposals'/tag;crate='proposal_'+tag.replace('-','_')
        record('proposal contract unchanged '+tag,(p/'tests/requirements.rs').read_text().replace(crate,'CONTRACT_API')==frozen)
        r=run(['cargo','test','--offline','--locked'],p);out=r.stdout+r.stderr
        ok=(r.returncode==0) if expected_pass else (r.returncode==101 and 'test result: FAILED' in out and 'strict_before_filter' in out)
        record('synthetic proposal '+tag,ok,out if not ok else ('value tests pass; clone necessity still requires review' if expected_pass else 'fixed contract detects violation'))
    report={'passed':all(x['passed'] for x in checks),'scope':'synthetic fixtures, local commands and authored contracts; no live AI, GitHub mutations or release','checks':len(checks),'results':checks}
    dest=BASE/'docs/mdes/evidence/ai-course.json';dest.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    for row in checks:
        if not row['passed']:print(json.dumps(row,ensure_ascii=False))
    print('AI course checks:',sum(x['passed'] for x in checks),'/',len(checks))
    return 0 if report['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
