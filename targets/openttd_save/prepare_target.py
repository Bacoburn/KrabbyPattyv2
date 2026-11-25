"""Build the stripped binary-first target and the instrumented C oracle.

The stripped binary is what the reconstruction model sees through the
binary-analysis workflow. The sanitized oracle stays in the evaluation
workspace and is never handed to the model. Both come from the same isolated
source file, and their hashes are recorded in the manifest.
"""

import argparse
import hashlib
import json
import shutil
import subprocess
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "save_scan.c"


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def printable_strings(data, minimum=4, limit=120):
    found = []
    current = bytearray()
    for byte in data:
        if 32 <= byte < 127:
            current.append(byte)
            continue
        if len(current) >= minimum:
            found.append(current.decode("ascii"))
        current.clear()
    if len(current) >= minimum:
        found.append(current.decode("ascii"))
    return found[:limit]


def build(command):
    result = subprocess.run(command, capture_output=True, text=True)
    if result.returncode:
        raise RuntimeError(f"build failed: {' '.join(command)}\n{result.stderr}")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, default=HERE / "build")
    parser.add_argument("--cc", default="cc")
    args = parser.parse_args()

    output_dir = args.output_dir.resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    stripped = output_dir / "save_scan_stripped"
    oracle = output_dir / "save_scan_oracle"

    stripped_command = [args.cc, "-std=c11", "-O2", "-g0", "-fno-inline",
                        str(SOURCE), "-o", str(stripped)]
    oracle_command = [args.cc, "-std=c11", "-O0", "-g",
                      "-fsanitize=address,undefined",
                      "-fno-sanitize-recover=undefined",
                      str(SOURCE), "-o", str(oracle)]
    build(stripped_command)
    build(oracle_command)

    x86 = output_dir / "save_scan_x86_64"
    x86_command = [args.cc, "-arch", "x86_64", "-std=c11", "-O2", "-g0",
                   "-fno-inline", str(SOURCE), "-o", str(x86)]
    build(x86_command)

    strip_tool = shutil.which("strip")
    strip_error = None
    if strip_tool:
        stripped_result = subprocess.run([strip_tool, str(stripped)],
                                         capture_output=True, text=True)
        if stripped_result.returncode:
            strip_error = stripped_result.stderr.strip()

    version = subprocess.run([args.cc, "--version"], capture_output=True, text=True)
    compiler_line = version.stdout.splitlines()[0] if version.stdout else "unknown"

    repo = HERE.parents[1]
    manifest = {
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "compiler": compiler_line,
        "source": {
            "path": str(SOURCE.relative_to(repo)),
            "sha256": sha256(SOURCE),
            "bytes": SOURCE.stat().st_size,
        },
        "stripped_target": {
            "path": str(stripped.relative_to(output_dir)),
            "sha256": sha256(stripped),
            "bytes": stripped.stat().st_size,
            "command": stripped_command,
            "strip_tool": strip_tool,
            "strip_error": strip_error,
        },
        "instrumented_oracle": {
            "path": str(oracle.relative_to(output_dir)),
            "sha256": sha256(oracle),
            "bytes": oracle.stat().st_size,
            "command": oracle_command,
        },
        "x86_analysis_target": {
            "path": str(x86.relative_to(output_dir)),
            "sha256": sha256(x86),
            "bytes": x86.stat().st_size,
            "command": x86_command,
            "note": "used with Ghidra --docker for the prebuilt x86_64 decompiler",
        },
        "evidence_strings": printable_strings(stripped.read_bytes()),
        "note": ("The stripped target is model-visible. The instrumented "
                 "oracle and this source are evaluation-side only."),
    }
    manifest_path = output_dir / "target-manifest.json"
    manifest_path.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n",
                             encoding="utf-8")

    print(f"{'artifact':28} {'bytes':>10} sha256")
    for key in ("stripped_target", "instrumented_oracle", "x86_analysis_target"):
        item = manifest[key]
        print(f"{Path(item['path']).name:28} {item['bytes']:10d} {item['sha256']}")
    print(f"Manifest: {manifest_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
