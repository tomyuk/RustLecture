#!/usr/bin/env python3
"""Regenerate lesson-two diagram and table images."""
from pathlib import Path
import subprocess
import sys
scripts = Path(__file__).resolve().parent
for name in ['render-figures.py', 'render-textbook-tables.py']:
    subprocess.run([sys.executable, str(scripts / name)], check=True)
