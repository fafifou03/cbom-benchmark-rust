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


prefix = Path(os.environ["NATIVE_ROOT"]).resolve()
extra = Path(os.getenv("OQS_ROOT", prefix)).resolve()
includes = ["-I" + str(p / "include") for p in (extra, prefix)]
directories = [str(p / "lib") for p in (extra, prefix)]
libraries = ["oqs", "ssl", "crypto", "gcrypt"]
flags = ["-L" + p for p in directories] + ["-l" + lib for lib in libraries]
if not win:
    os.environ["LD_LIBRARY_PATH"] = os.pathsep.join(directories + [os.getenv("LD_LIBRARY_PATH", "")])
else:
    os.environ["PATH"] = os.pathsep.join([str(p / "bin") for p in (extra, prefix)] + [os.environ["PATH"]])
os.environ["OPENSSL_MODULES"] = str(prefix / "lib" / "ossl-modules")
cc = os.environ.get("CC", "cc")

obj = build / "bridge.o"
run(cc, "-fPIC", *includes, "-c", "native/bridge.c", "-o", obj)
run(os.environ.get("AR", "ar"), "rcs", build / "libbridge.a", obj)
link = ["-Lnative=" + str(build)] + ["-Lnative=" + p for p in directories]
link += ["-lstatic=bridge"] + ["-l" + lib for lib in libraries]

target = Path(os.getenv("CARGO_TARGET_DIR", build / "target")).resolve()
run("cargo", "rustc", "--locked", "--target-dir", target, "--", *link)
run(target / "debug" / ("inventory-cases.exe" if win else "inventory-cases"), *args)
