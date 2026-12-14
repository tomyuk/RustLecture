#!/usr/bin/env python3
"""Verify the AI lessons (11-13): frozen contracts, synthetic AI proposals and the --fail-on CLI contract.

Lessons 11-13 extend the course CLI `logsum` with `--fail-on LEVEL`. The acceptance contract lives in
`contracts/acceptance.rs.in` and must be byte-identical to `tests/requirements.rs` of the starter and the
reference. Lesson 12 reuses lesson 11's contract unchanged; lesson 13 revises it (recorded in frozen.json).
Lesson 12's AI proposals are diffs against lesson 11's starter; each is applied to a throwaway copy.
"""
from pathlib import Path
import hashlib,json,os,shutil,subprocess,sys,tempfile
BASE=Path(__file__).resolve().parents[2]
def run(command,cwd=BASE,env=None):return subprocess.run(command,cwd=cwd,capture_output=True,text=True,timeout=300,env=env)
def lesson(n):return next((BASE/'lectures').glob(f'{n:02}-*'))
def main():
    checks=[]
    def record(name,ok,detail=''):checks.append({'name':name,'passed':bool(ok),'detail':detail})
    digests={}
    for n in [11,12,13]:
        root=lesson(n);dest=root/'materials/validation-results.json'
        r=run([sys.executable,str(BASE/'shared/scripts/verify-lesson.py'),str(n),'--report',str(dest)])
        record(f'lesson {n} package/examples/artifacts',r.returncode==0,r.stdout+r.stderr if r.returncode else '')
        report=json.loads(dest.read_text());record(f'lesson {n} no hidden failures',report['passed'])
        contract=(root/'contracts/acceptance.rs.in').read_bytes();digest=hashlib.sha256(contract).hexdigest();digests[n]=digest
        frozen=json.loads((root/'contracts/frozen.json').read_text())
        record(f'lesson {n} frozen digest',digest==frozen['sha256'])
        for folder in ['exercises/starter','solutions/reference']:
            record(f'lesson {n} {folder} uses the frozen contract',(root/folder/'tests/requirements.rs').read_bytes()==contract)
        red=json.loads((root/'materials/red-evidence.json').read_text())
        record(f'lesson {n} Red observed on the starter',red['observed'] and red['returncode']==101 and red['test_sha256']==digest)
    record('lesson 12 reuses lesson 11 contract unchanged',digests[11]==digests[12])
    frozen13=json.loads((lesson(13)/'contracts/frozen.json').read_text())
    record('lesson 13 revision names lesson 11 contract',frozen13.get('previous_sha256')==digests[11] and frozen13.get('revision_reason'))
    # Synthetic AI proposals: diff against lesson 11's starter, run the full contract including ignored tests.
    expectations={'exit-early':['fail_on_error_exits_3_after_full_report'],'count-rejected':['skipped_lines_never_count'],'extra-clone':[]}
    starter=lesson(11)/'exercises/starter'
    for tag,failing in expectations.items():
        diff=lesson(12)/'examples/proposals'/f'{tag}.diff'
        with tempfile.TemporaryDirectory(prefix='logsum-proposal-') as tmp:
            copy=Path(tmp)/'starter';shutil.copytree(starter,copy,ignore=shutil.ignore_patterns('target'))
            p=run(['patch','-p1','--quiet','-i',str(diff)],copy)
            if p.returncode:record('proposal applies '+tag,False,p.stdout+p.stderr);continue
            env={**os.environ,'CARGO_TARGET_DIR':os.path.join(tempfile.gettempdir(),'rustlecture-proposal-target-'+tag)}  # never the starter's own target
            r=run(['cargo','test','--offline','--locked','--test','requirements','--','--include-ignored'],copy,env);out=r.stdout+r.stderr
            if failing:ok=r.returncode==101 and all(f'    {name}' in out for name in failing)
            else:ok=r.returncode==0
            record('synthetic proposal '+tag,ok,out[-2000:] if not ok else ('all contract tests pass; the clone still needs review' if not failing else 'contract detects: '+', '.join(failing)))
    report={'passed':all(x['passed'] for x in checks),'scope':'synthetic fixtures, local commands and authored contracts; no live AI, GitHub mutations or release','checks':len(checks),'results':checks}
    dest=BASE/'docs/mdes/evidence/ai-course.json';dest.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    for row in checks:
        if not row['passed']:print(json.dumps(row,ensure_ascii=False)[:3000])
    print('AI course checks:',sum(x['passed'] for x in checks),'/',len(checks))
    return 0 if report['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
