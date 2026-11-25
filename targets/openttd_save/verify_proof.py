"""Run the Kani proof for the OpenTTD target and save a report.

Install once with: cargo install --locked kani-verifier && cargo kani setup
"""

import argparse
import os
import shutil
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent


def find_kani():
    found = shutil.which("kani")
    if found:
        return found
    bundled = Path.home() / ".cargo" / "bin" / "kani"
    if bundled.is_file():
        return str(bundled)
    raise SystemExit("kani not found; install with cargo install --locked kani-verifier")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, default=HERE / "candidate.rs")
    parser.add_argument("--proof", type=Path, default=HERE / "proof.rs")
    parser.add_argument("--output", type=Path, default=HERE / "build" / "kani-report.log")
    parser.add_argument("--timeout", type=int, default=600)
    args = parser.parse_args()

    kani = find_kani()
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    environment = os.environ.copy()
    environment["PATH"] = str(Path(kani).parent) + os.pathsep + environment["PATH"]

    with __import__("tempfile").TemporaryDirectory(prefix="kp-kani-") as directory:
        workspace = Path(directory)
        shutil.copyfile(args.candidate.resolve(), workspace / "candidate.rs")
        shutil.copyfile(args.proof.resolve(), workspace / "proof.rs")
        result = subprocess.run(
            [kani, "proof.rs", "--harness", "verify", "--exact",
             "--output-format=regular", "-Z", "concrete-playback",
             "--concrete-playback=print"],
            cwd=workspace, env=environment, capture_output=True, text=True,
            timeout=args.timeout)
        report = result.stdout + result.stderr
        output.write_text(report, encoding="utf-8")

    successful = (result.returncode == 0
                  and "VERIFICATION:- SUCCESSFUL" in result.stdout)
    for line in report.splitlines():
        if line.startswith(("RESULTS:", "VERIFICATION:-")):
            print(line)
    print(f"Report: {output}")
    return 0 if successful else 1


if __name__ == "__main__":
    raise SystemExit(main())
