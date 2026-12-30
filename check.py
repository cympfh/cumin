#!/usr/bin/env python3
"""Runs `cuminc` for all ```rust blocks in the book.

- Lines beginning with `# ` are hidden in the book, but are parts of the code.
- A block with a comment `// Error` must fail. Others must be compiled.
  With `// Error: message`, the error must contain the message.
- If a ```json block follows, the output must be equal to it.
"""
import json
import os
import pathlib
import re
import subprocess
import sys

BLOCK = re.compile(r"^```rust\n(.*?)^```\n(?:\n```json\n(.*?)^```\n)?", re.S | re.M)
ENV = {**os.environ, "STAGE": "production", "USER": "cympfh"}

count = failed = 0
root = pathlib.Path(__file__).parent
for path in sorted([*root.glob("src/**/*.md"), *root.glob("ja/src/**/*.md"), root / "README.md"]):
    for code, expected in BLOCK.findall(path.read_text()):
        code = re.sub(r"^# ?", "", code, flags=re.M)
        result = subprocess.run(
            ["cuminc"], input=code, capture_output=True, text=True, env=ENV, cwd=root / "examples"
        )
        error = re.search(r"// Error(?:: (.*))?", code)
        ok = (result.returncode != 0) == bool(error)
        if ok and error and error[1]:
            ok = error[1] in result.stderr
        if ok and expected:
            ok = json.loads(result.stdout) == json.loads(expected)
        count += 1
        if not ok:
            failed += 1
            print(f"--- {path.relative_to(root)}\n{code}\n=> {result.stdout}{result.stderr}")
print(f"{count} blocks, {failed} failed")
sys.exit(failed != 0)
