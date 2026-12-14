#!/usr/bin/env python3
"""Verify the distributed lesson. Starter is intentionally unimplemented."""
from pathlib import Path
import json
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent

def run(command, cwd):
    result = subprocess.run(command, cwd=cwd, text=True, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, timeout=120)
    return result.returncode, result.stdout

def main():
    reports = []
    for package in ['examples', 'examples/demo', 'exercises/starter', 'solutions/reference']:
        folder = ROOT / package
        commands = [
            ['cargo', 'fmt', '--all', '--', '--check'],
            ['cargo', 'check', '--offline', '--locked', '--all-targets'],
            ['cargo', 'test', '--offline', '--locked'],
            ['cargo', 'clippy', '--offline', '--locked', '--all-targets', '--', '-D', 'warnings'],
        ]
        for command in commands:
            code, output = run(command, folder)
            red = package == 'exercises/starter' and command[1] == 'test'
            passed = (code == 101 and '0 passed; 6 failed; 4 ignored' in output
                      and output.count('not yet implemented: 件数・合計・最大値を計算してください') == 6) if red else code == 0
            reports.append({'package': package, 'command': command, 'exit_code': code,
                            'expected_starter_failure': red, 'passed': passed, 'output': output})
    examples = [
        ('basics', 'count=3\nlabel=records\n'),
        ('summary', 'count=3 total=11 maximum=Some(8)\n'),
    ]
    for name, expected in examples:
        command = ['cargo', 'run', '--quiet', '--offline', '--locked', '--bin', name]
        code, output = run(command, ROOT / 'examples/demo')
        reports.append({'bin': name, 'exit_code': code, 'passed': code == 0 and output == expected, 'output': output})
    for name in ['sample_02', 'sample_03']:
        code, output = run(['cargo', 'run', '--quiet', '--offline', '--locked', '--bin', name], ROOT / 'examples')
        reports.append({'bin': name, 'exit_code': code, 'passed': code == 0, 'output': output})
    code, output = run(['cargo', 'run', '--quiet', '--offline', '--locked'], ROOT / 'solutions/reference')
    expected = 'all=(3, 11, Some(8))\nnonnegative=(2, 13, Some(8))\n'
    reports.append({'bin': 'reference', 'exit_code': code, 'passed': code == 0 and output == expected, 'output': output})
    with tempfile.TemporaryDirectory(prefix='lecture01-diagnostics-') as scratch:
        for name, expected in [('immutable', 'E0384'), ('semicolon', 'E0308'), ('branch_type', 'E0308')]:
            code, output = run(['rustc', '--edition=2024', '--error-format=json', '--out-dir', scratch,
                                str(ROOT / 'examples/diagnostics' / f'{name}.rs')], ROOT)
            codes = []
            for line in output.splitlines():
                try:
                    item = json.loads(line)
                    if item.get('code'):
                        codes.append(item['code']['code'])
                except json.JSONDecodeError:
                    pass
            reports.append({'diagnostic': name, 'expected': expected, 'actual': codes,
                            'passed': code != 0 and expected in codes})
    passed = all(report['passed'] for report in reports)
    print(json.dumps({'passed': passed, 'checks': len(reports), 'reports': reports}, ensure_ascii=False, indent=2))
    return 0 if passed else 1

if __name__ == '__main__':
    raise SystemExit(main())
