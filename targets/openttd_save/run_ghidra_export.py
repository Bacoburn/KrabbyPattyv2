"""Export Ghidra decompilation evidence for the stripped save_scan target.

Ghidra 12.2 and JDK 25 live under open/infra/tools and Homebrew. The exported
text is evidence for the model-visible reconstruction workspace; the original
C source and instrumented oracle stay evaluation-side.

On Apple Silicon the release ships no native ARM decompiler, so --docker runs
an AMD64 Linux container with an x86_64 build of the same component.
"""

import argparse
import os
import shlex
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
RELATIVE = HERE.relative_to(REPO)
GHIDRA = Path("/Users/vansh/Development/open/infra/tools/ghidra_12.2_PUBLIC")
JAVA_HOME = Path("/opt/homebrew/opt/openjdk@25")
DOCKER_IMAGE = "eclipse-temurin:25-jdk"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=None)
    parser.add_argument("--output", type=Path, default=HERE / "build" / "ghidra-evidence.txt")
    parser.add_argument("--project-dir", type=Path, default=HERE / "build" / "ghidra-project")
    parser.add_argument("--docker", action="store_true",
                        help="use an AMD64 Linux container for the decompiler")
    args = parser.parse_args()

    default_name = "save_scan_x86_64" if args.docker else "save_scan_stripped"
    binary = args.binary or HERE / "build" / default_name
    if not binary.is_file():
        raise SystemExit(f"missing {binary}; run prepare_target.py first")
    if not (GHIDRA / "support" / "analyzeHeadless").is_file():
        raise SystemExit(f"Ghidra not found at {GHIDRA}")

    args.output.parent.mkdir(parents=True, exist_ok=True)
    environment = os.environ.copy()
    if args.docker:
        try:
            output_in = "/repo/" + str(args.output.resolve().relative_to(REPO))
        except ValueError:
            raise SystemExit("with --docker, --output must be inside the repository")
        binary_in = "/repo/" + str(binary.resolve().relative_to(REPO))
        script_in = "/repo/" + str(RELATIVE / "ghidra")
        inner = (
            "mkdir -p /tmp/ghidra-project && exec "
            "/ghidra/support/analyzeHeadless /tmp/ghidra-project save_scan "
            f"-import {shlex.quote(binary_in)} "
            f"-scriptPath {shlex.quote(script_in)} "
            f"-postScript AnalyzeSaveScan.java {shlex.quote(output_in)} "
            "-deleteProject"
        )
        command = [
            "docker", "run", "--rm", "--platform", "linux/amd64",
            "-v", f"{GHIDRA}:/ghidra", "-v", f"{REPO}:/repo",
            "-w", "/repo", DOCKER_IMAGE, "bash", "-lc", inner,
        ]
    else:
        args.project_dir.mkdir(parents=True, exist_ok=True)
        environment["JAVA_HOME"] = str(JAVA_HOME)
        environment["PATH"] = str(JAVA_HOME / "bin") + os.pathsep + environment["PATH"]
        command = [
            str(GHIDRA / "support" / "analyzeHeadless"),
            str(args.project_dir.resolve()), "save_scan_export",
            "-import", str(binary.resolve()),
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
