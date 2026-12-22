import concurrent.futures as cf
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

UI = Path(__file__).resolve().parent.parent / "flutter_ui"
FLUTTER = shutil.which("flutter")
os.environ.setdefault("LUMIT_USER_DIRS", str(Path(tempfile.gettempdir()) / "lumit-dev-data"))


def run(path):
    done = subprocess.run(
        [FLUTTER, "test", "--no-pub", str(path.relative_to(UI))],
        cwd=UI, capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    lines = re.split(r"[\r\n]+", done.stdout)
    count = re.findall(r"\+(\d+)", done.stdout)
    fails = sorted({line.split(": ", 1)[-1][:150] for line in lines if "[E]" in line})
    return path.name, done.returncode, count[-1] if count else "0", fails


def main():
    if FLUTTER is None:
        sys.exit("flutter is not on PATH")
    if len(sys.argv) != 2:
        sys.exit("usage: python handoff/run_tests.py <regex found inside the test files>")
    wanted = re.compile(sys.argv[1])
    files = sorted(
        f for f in (UI / "test").rglob("*_test.dart")
        if not f.name.startswith("tmp_") and wanted.search(f.read_text(encoding="utf-8"))
    )
    bad = 0
    with cf.ThreadPoolExecutor(4) as pool:
        for name, code, count, fails in pool.map(run, files):
            if code:
                bad += 1
                print("FAIL", name, "passed", count, fails)
    print(len(files), "files,", bad, "with failures")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
