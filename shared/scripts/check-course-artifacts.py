#!/usr/bin/env python3
"""Check curriculum artifacts and policy structure; does not certify MDES operations."""
from pathlib import Path
import hashlib,json,re,struct
BASE=Path(__file__).resolve().parents[2]
def main():
    checks=[]
    def record(name,ok,detail=''):checks.append({'name':name,'passed':bool(ok),'detail':detail})
    source=json.loads((BASE/'docs/mdes/manifest-source.json').read_text())
    actual=BASE/'docs/standards/zyx-mdes-manifest.md'
    record('manifest reference sha256',hashlib.sha256(actual.read_bytes()).hexdigest()==source['local_sha256'])
    for n in range(1,14):
        r=next((BASE/'lectures').glob(f'{n:02}-*'))
        required=['README.md','syllabus.md','mdes.md','materials/textbook.md','materials/hands-on.md','materials/slides.md','materials/instructor-guide.md','materials/review-questions.md','materials/design-note.md','materials/validation.md','assignments/homework.md','assignments/preparation.md','assignments/submission-template.md','exercises/README.md','solutions/README.md']
        record(f'lesson {n} required files',all((r/x).is_file() for x in required))
        m=(r/'mdes.md').read_text();record(f'lesson {n} four-phase companion',all(x in m for x in ['Manifest','Design','Evolve','Sustain','未実施']))
        t=(r/'materials/textbook.md').read_text()
        record(f'lesson {n} PNG references',len(re.findall(r'!\[[^\]]*\]\([^)]*\.png\)',t))>=3)
    broken=[];count=0
    # Walk only project content; skip generated build output and VCS data.
    import os
    for current,dirs,files in os.walk(BASE):
        dirs[:]=[d for d in dirs if d not in ['target','.git','__pycache__']]
        for name in files:
            path=Path(current)/name
            if path.suffix=='.md':
                for target in re.findall(r'\]\(([^)]+)\)',path.read_text()):
                    if '://' in target or target.startswith('#'):continue
                    count+=1
                    if not (path.parent/target.split('#')[0]).exists():broken.append(f'{path.relative_to(BASE)}: {target}')
            if path.suffix=='.png':
                raw=path.read_bytes();record('PNG '+str(path.relative_to(BASE)),raw[:8]==b'\x89PNG\r\n\x1a\n' and all(struct.unpack('>II',raw[16:24])))
            if name=='Cargo.toml':
                record('own-crate unsafe policy '+str(path.relative_to(BASE)),bool(re.search(r'(?ms)^\[lints\.rust\]\s*\n(?:(?!^\[).)*?^unsafe_code\s*=\s*"forbid"',path.read_text())))
    record('local Markdown references',not broken,f'{count} references; '+'; '.join(broken))
    for n in [11,12,13]:
        r=next((BASE/'lectures').glob(f'{n:02}-*'));contract=(r/'contracts/acceptance.rs.in').read_bytes()
        meta=json.loads((r/'contracts/frozen.json').read_text())
        record(f'lesson {n} frozen contract hash',hashlib.sha256(contract).hexdigest()==meta['sha256'])
        for folder,crate in [('examples/demo',f'lecture{n}_demo'),('solutions/reference',f'lecture{n}_reference')]:
            data=(r/folder/'tests/requirements.rs').read_text().replace(crate,'CONTRACT_API').encode()
            record(f'lesson {n} {folder} fixed contract',data==contract)
    report={'passed':all(x['passed'] for x in checks),'scope':'artifact structure and own-code policy only; not proof of Issue/Branch/PR/act/release execution','checks':len(checks),'results':checks}
    dest=BASE/'docs/mdes/evidence/artifacts.json';dest.parent.mkdir(parents=True,exist_ok=True);dest.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    for row in checks:
        if not row['passed']:print(json.dumps(row,ensure_ascii=False))
    print(f'Artifact checks: {sum(x["passed"] for x in checks)}/{len(checks)}; MDES operations not certified.')
    return 0 if report['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
