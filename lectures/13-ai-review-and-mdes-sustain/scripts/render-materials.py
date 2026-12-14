#!/usr/bin/env python3
"""Regenerate this lesson's PNG diagrams and tables."""
from pathlib import Path
import subprocess,sys
root=Path(__file__).resolve().parents[3]
raise SystemExit(subprocess.run([sys.executable,str(root/'shared/scripts/render-lesson.py'),'13']).returncode)
