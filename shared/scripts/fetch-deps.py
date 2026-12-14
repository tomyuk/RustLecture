#!/usr/bin/env python3
"""Fetch the pinned dependencies of every Cargo package in the course.

The course uses crates from crates.io (anyhow, thiserror, clap, rayon, tokio). Every package keeps its
Cargo.lock, and `cargo fetch --locked` downloads exactly those versions. The verification scripts then
build with `--offline --locked`, so a network failure shows up here and not as a confusing build error.

Usage: python3 shared/scripts/fetch-deps.py [--audit]
  --audit  also run `cargo audit` on every Cargo.lock (needs cargo-audit installed)
"""
from pathlib import Path
import subprocess,sys
BASE=Path(__file__).resolve().parents[2]
def packages():
    for manifest in sorted(BASE.rglob('Cargo.toml')):
        if 'target' in manifest.parts or '.git' in manifest.parts:continue
        yield manifest
def main():
    audit='--audit' in sys.argv[1:];ok=True
    for manifest in packages():
        r=subprocess.run(['cargo','fetch','--locked','--manifest-path',str(manifest)],capture_output=True,text=True)
        print(f'fetch {manifest.parent.relative_to(BASE)} : {r.returncode}')
        if r.returncode:print(r.stderr);ok=False
        lock=manifest.parent/'Cargo.lock'
        if audit and lock.exists() and '[[package]]\nname = "' in lock.read_text() and lock.read_text().count('[[package]]')>1:
            a=subprocess.run(['cargo','audit','--file',str(lock)],capture_output=True,text=True)
            print(f'audit {lock.relative_to(BASE)} : {a.returncode}')
            if a.returncode:print(a.stdout+a.stderr);ok=False
    return 0 if ok else 1
if __name__=='__main__':raise SystemExit(main())
