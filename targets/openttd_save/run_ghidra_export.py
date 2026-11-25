"""Export Ghidra decompilation evidence for the stripped save_scan target.

Ghidra 12.2 and JDK 25 live under open/infra/tools and Homebrew. The exported
text is evidence for the model-visible reconstruction workspace; the original
C source and instrumented oracle stay evaluation-side.
"""

import argparse
import os
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
GHIDRA = Path("/Users/vansh/Development/open/infra/tools/ghidra_12.2_PUBLIC")
JAVA_HOME = Path("/opt/homebrew/opt/openjdk@25")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=HERE / "build" / "save_scan_stripped")
    parser.add_argument("--output", type=Path, default=HERE / "build" / "ghidra-evidence.txt")
    parser.add_argument("--project-dir", type=Path, default=HERE / "build" / "ghidra-project")
    args = parser.parse_args()

    if not args.binary.is_file():
        raise SystemExit(f"missing {args.binary}; run prepare_target.py first")
    if not (GHIDRA / "support" / "analyzeHeadless").is_file():
        raise SystemExit(f"Ghidra not found at {GHIDRA}")

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.project_dir.mkdir(parents=True, exist_ok=True)
    environment = os.environ.copy()
    environment["JAVA_HOME"] = str(JAVA_HOME)
    environment["PATH"] = str(JAVA_HOME / "bin") + os.pathsep + environment["PATH"]

    command = [
        str(GHIDRA / "support" / "analyzeHeadless"),
        str(args.project_dir.resolve()), "save_scan_export",
        "-import", str(args.binary.resolve()),
        "-scriptPath", str((HERE / "ghidra").resolve()),
        "-postScript", "AnalyzeSaveScan.java", str(args.output.resolve()),
        "-deleteProject",
    ]
    result = subprocess.run(command, env=environment, capture_output=True,
                            text=True, timeout=900)
    print("\n".join(result.stdout.splitlines()[-12:]))
    if result.returncode:
        print("\n".join(result.stderr.splitlines()[-12:]))
    return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())
