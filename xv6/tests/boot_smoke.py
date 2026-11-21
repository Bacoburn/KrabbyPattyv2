"""Boot built xv6 x86 disk images and exercise the shell over its serial console."""

import argparse
import os
from pathlib import Path
import re
import selectors
import secrets
import shutil
import subprocess
import sys
import tempfile
import time


PROMPT = re.compile(rb"(?:^|\n)\$ ")
TRANSCRIPT_LIMIT = 64 * 1024


class SmokeFailure(Exception):
    pass


def check_shell(process, timeout, *, boot_marker=None, usertests=False):
    deadline = time.monotonic() + timeout
    marker = f"XV6_BOOT_OK_{secrets.token_hex(4)}".encode()
    output_line = re.compile(rb"(?:^|\n)" + marker + rb"\r?\n")
    stages = []
    if boot_marker is not None:
        boot_line = re.compile(rb"(?:^|\n)" + re.escape(boot_marker) + rb"(?=\r?\n)")
        stages.append((boot_line, f"kernel marker {boot_marker.decode()}", None))
    stages.extend([
        (PROMPT, "initial shell prompt", b"echo " + marker + b"\n"),
        (output_line, "standalone echo output", None),
        (PROMPT, "returning shell prompt", b"usertests\n" if usertests else None),
    ])
    if usertests:
        stages.extend([
            (re.compile(rb"(?:^|\n)ALL TESTS PASSED(?=\r?\n)"), "usertests success marker", None),
            (PROMPT, "shell prompt after usertests", None),
        ])
    stages = iter(stages)
    pattern, stage, command = next(stages)
    pending = transcript = b""
    try:
        with selectors.DefaultSelector() as selector:
            selector.register(process.stdout, selectors.EVENT_READ)
            while True:
                if not selector.select(max(0, deadline - time.monotonic())):
                    raise SmokeFailure(f"timed out waiting for {stage}")
                chunk = os.read(process.stdout.fileno(), 4096)
                if not chunk:
                    raise SmokeFailure(f"QEMU closed its console before {stage}")
                transcript = (transcript + chunk)[-TRANSCRIPT_LIMIT:]
                pending += chunk
                while match := pattern.search(pending):
                    pending = pending[match.end():]
                    if command is not None:
                        process.stdin.write(command)
                        process.stdin.flush()
                    next_stage = next(stages, None)
                    if next_stage is None:
                        return
                    pattern, stage, command = next_stage
                # Preserve enough trailing bytes for a match split across reads.
                if len(pending) > TRANSCRIPT_LIMIT:
                    pending = pending[-TRANSCRIPT_LIMIT:]
                if time.monotonic() >= deadline:
                    raise SmokeFailure(f"timed out waiting for {stage}")
    except (SmokeFailure, BrokenPipeError) as error:
        tail = transcript[-4000:].decode(errors="replace").strip()
        raise SmokeFailure(f"{error}\nConsole tail:\n{tail}") from error


def smoke(checkout, qemu, timeout, *, boot_marker=None, usertests=False):
    for name in ("xv6.img", "fs.img"):
        if not (checkout / name).is_file():
            raise SmokeFailure(f"missing {checkout / name}; build xv6.img and fs.img first")
    command = [
        qemu, "-machine", "pc,accel=tcg", "-display", "none", "-monitor", "none",
        "-serial", "stdio", "-net", "none", "-no-reboot",
        "-smp", "2", "-m", "512",
        "-drive", "file=xv6.img,index=0,media=disk,format=raw",
        "-drive", "file=fs.img,index=1,media=disk,format=raw",
    ]
    with tempfile.TemporaryDirectory(prefix="xv6-smoke-") as directory:
        for name in ("xv6.img", "fs.img"):
            shutil.copyfile(checkout / name, Path(directory) / name)
        with subprocess.Popen(
            command, cwd=directory, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, bufsize=0,
        ) as process:
            try:
                check_shell(process, timeout, boot_marker=boot_marker, usertests=usertests)
            finally:
                if process.poll() is None:
                    process.terminate()
                    try:
                        process.wait(timeout=3)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait()


def find_qemu(qemu):
    path = (shutil.which(qemu) if qemu else
            shutil.which("qemu-system-i386") or shutil.which("qemu-system-x86_64"))
    if path is None:
        raise SmokeFailure("QEMU executable not found; install qemu-system-x86 or pass --qemu")
    return str(Path(path).absolute())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path, help="xv6 checkout containing xv6.img and fs.img")
    parser.add_argument("--qemu", help="QEMU executable (default: discover an x86 emulator on PATH)")
    parser.add_argument("--timeout", type=int, default=30, help="total console timeout in seconds")
    args = parser.parse_args()
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    try:
        smoke(args.checkout, find_qemu(args.qemu), args.timeout)
    except (SmokeFailure, OSError) as error:
        print(f"xv6 boot smoke test failed: {error}", file=sys.stderr)
        return 1
    print("xv6 boot smoke test passed: shell started, echo ran, and the prompt returned.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
