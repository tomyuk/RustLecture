#!/usr/bin/env python3
"""Verify this lesson's distributed initial state."""
from pathlib import Path
import subprocess,sys
root=Path(__file__).resolve().parents[3]
raise SystemExit(subprocess.run([sys.executable,str(root/'shared/scripts/verify-lesson.py'),'11']).returncode)
