#!/usr/bin/env python3
"""Verify lessons 3–10 and the final-project baseline.

Uses four independent subprocess workers; expects untouched distributed starters.
"""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor,as_completed
import json,subprocess,sys
BASE=Path(__file__).resolve().parents[2]
def lesson(number):
    root=next((BASE/'lectures').glob(f'{number:02}-*'));report=root/'materials/validation-results.json'
    result=subprocess.run([sys.executable,str(BASE/'shared/scripts/verify-lesson.py'),str(number),'--report',str(report)],capture_output=True,text=True)
    if result.returncode:
        raise RuntimeError(f'Lesson {number} verification failed:\n{result.stdout}\n{result.stderr}')
    data=json.loads(report.read_text())
    print(f'Lesson {number}: {data["checks"]} checks; passed={data["passed"]}',flush=True)
    return data

def main():
    with ThreadPoolExecutor(max_workers=4) as pool:
        reports=[job.result() for job in as_completed([pool.submit(lesson,n) for n in range(3,11)])]
    project=[]
    for command in [['cargo','fmt','--all','--','--check'],['cargo','check','--offline','--locked','--all-targets'],['cargo','test','--offline','--locked'],['cargo','clippy','--offline','--locked','--all-targets','--','-D','warnings']]:
        result=subprocess.run(command,cwd=BASE/'project/log-summary',capture_output=True,text=True)
        project.append({'command':command[1],'passed':result.returncode==0})
        if result.returncode:print(result.stdout+result.stderr)
    data={'passed':all(r['passed'] for r in reports) and all(r['passed'] for r in project),'lesson_checks':sum(r['checks'] for r in reports),'lessons':[{k:r[k] for k in ['lesson','passed','checks']} for r in sorted(reports,key=lambda r:r['lesson'])],'final_project':project}
    (BASE/'docs/materials-validation.json').write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    return 0 if data['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
