#!/usr/bin/env python3
"""Commands shared by local host checks and the configured Actions/act jobs.

A host success is not an act success, PR approval or MDES completion certificate.
"""
from pathlib import Path
import argparse,json,os,subprocess,sys,hashlib
BASE=Path(__file__).resolve().parents[2]
def main():
    p=argparse.ArgumentParser();p.add_argument('--mode',choices=['fast','full'],default='fast');args=p.parse_args()
    commands=[]
    def execute(name,cmd,cwd=BASE):
        r=subprocess.run(cmd,cwd=cwd,capture_output=True,text=True,timeout=600)
        commands.append({'name':name,'command':cmd,'cwd':str(Path(cwd).relative_to(BASE)),'passed':r.returncode==0,'exit_code':r.returncode})
        print(name,':',r.returncode,flush=True)
        if r.returncode:print(r.stdout+r.stderr,flush=True)
        return r.returncode==0
    ok=execute('artifacts and own-code policy',[sys.executable,'shared/scripts/check-course-artifacts.py'])
    if args.mode=='fast':
        for n in [11,12,13]:
            root=next((BASE/'lectures').glob(f'{n:02}-*'))/'solutions/reference'
            for cmd in [['cargo','fmt','--all','--','--check'],['cargo','test','--offline','--locked'],['cargo','clippy','--offline','--locked','--all-targets','--','-D','warnings']]:ok=execute(f'lesson {n} '+cmd[1],cmd,root) and ok
    else:
        for n in [1,2]:
            script=next((BASE/'lectures').glob(f'{n:02}-*'))/'scripts/verify-materials.py'
            ok=execute(f'lesson {n} original verification',[sys.executable,str(script)]) and ok
        ok=execute('lessons 3-10 and final-project',[sys.executable,'shared/scripts/verify-course.py']) and ok
        ok=execute('AI lessons and fixed regressions',[sys.executable,'shared/scripts/verify-ai-course.py']) and ok
        # Build all distributed examples/starters/references, excluding intentionally bad proposal tests.
        for n in range(1,14):
            root=next((BASE/'lectures').glob(f'{n:02}-*'))
            packages=[root/'examples/demo',root/'exercises/starter',root/'solutions/reference']
            if n==1:packages.append(root/'examples')
            for package in packages:ok=execute(f'build lesson {n} {package.relative_to(root)}',['cargo','build','--offline','--locked','--all-targets'],package) and ok
    result={'mode':args.mode,'execution_surface':'configured runner' if os.environ.get('GITHUB_ACTIONS') else 'local host','passed':ok,'commands':commands,'complete_mdes_operational_gate':False,'not_certified':['Issue/PR existence and review','dedicated branch ancestry','local act execution on this host','GitHub branch protection','release'],'security_note':'Own-code unsafe policy only in this script. Refreshed advisory audit is a separate workflow step.'}
    folder=BASE/'docs/mdes/evidence';folder.mkdir(exist_ok=True,parents=True);(folder/f'host-{args.mode}.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
    return 0 if ok else 1
if __name__=='__main__':raise SystemExit(main())
