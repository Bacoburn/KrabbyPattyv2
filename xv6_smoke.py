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


def check_shell(process, timeout):
    deadline = time.monotonic() + timeout
    marker = f"XV6_BOOT_OK_{secrets.token_hex(4)}".encode()
    output_line = re.compile(rb"(?:^|\n)" + marker + rb"\r?\n")
    stages = iter([
        (PROMPT, "initial shell prompt"),
        (output_line, "standalone echo output"),
        (PROMPT, "returning shell prompt"),
    ])
    pattern, stage = next(stages)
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
                    if stage == "initial shell prompt":
                        process.stdin.write(b"echo " + marker + b"\n")
                        process.stdin.flush()
                    next_stage = next(stages, None)
                    if next_stage is None:
                        return
                    pattern, stage = next_stage
                # Preserve enough trailing bytes for a match split across reads.
                if len(pending) > TRANSCRIPT_LIMIT:
                    pending = pending[-TRANSCRIPT_LIMIT:]
                if time.monotonic() >= deadline:
                    raise SmokeFailure(f"timed out waiting for {stage}")
    except (SmokeFailure, BrokenPipeError) as error:
        tail = transcript[-4000:].decode(errors="replace").strip()
        raise SmokeFailure(f"{error}\nConsole tail:\n{tail}") from error


def smoke(checkout, qemu, timeout):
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
                check_shell(process, timeout)
            finally:
                if process.poll() is None:
                    process.terminate()
                    try:
                        process.wait(timeout=3)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path, help="xv6 checkout containing xv6.img and fs.img")
    parser.add_argument("--qemu", help="QEMU executable (default: discover an x86 emulator on PATH)")
    parser.add_argument("--timeout", type=int, default=30, help="total console timeout in seconds")
    args = parser.parse_args()
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    if args.qemu:
        qemu = shutil.which(args.qemu)
    else:
        qemu = shutil.which("qemu-system-i386") or shutil.which("qemu-system-x86_64")
    if qemu is None:
        parser.error("QEMU executable not found; install qemu-system-x86 or pass --qemu")
    try:
        smoke(args.checkout, str(Path(qemu).absolute()), args.timeout)
    except (SmokeFailure, OSError) as error:
        print(f"xv6 boot smoke test failed: {error}", file=sys.stderr)
        return 1
    print("xv6 boot smoke test passed: shell started, echo ran, and the prompt returned.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
