"""Build a clean executable and run all cases or a single case ID."""
import os
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parent
os.chdir(root)
build = root / ".build"
build.mkdir(exist_ok=True)
win = os.name == "nt"
args = sys.argv[1:]
if len(args) > 1:
    raise SystemExit("Pass one case ID or omit it to run everything.")


def run(*cmd):
    subprocess.run([str(s) for s in cmd], check=True)


target = Path(os.getenv("CARGO_TARGET_DIR", build / "target")).resolve()
run("cargo", "rustc", "--locked", "--target-dir", target, "--")
run(target / "debug" / ("inventory-cases.exe" if win else "inventory-cases"), *args)
