"""Boot built xv6 x86 disk images and exercise the shell over its serial console."""

import os
from pathlib import Path
import re
import selectors
import secrets
import shutil
import subprocess
import tempfile
import time


PROMPT = re.compile(rb"(?:^|\n)\$ ")
PANIC = re.compile(rb": panic: [^\r\n]*\r?\n")
LINK_CHECK_FAILURE = re.compile(rb"(?:^|\n)XV6_LINK_CHECKS_FAIL ([^\r\n]+)\r?\n")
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
        (PROMPT, "initial shell prompt", b"mkdir rust-test\n"),
        (PROMPT, "shell prompt after mkdir", b"mkdir /rust-test//nested\n"),
        (PROMPT, "shell prompt after nested mkdir", b"echo " + marker + b" > /rust-test//nested/value\n"),
        (PROMPT, "shell prompt after writing the test file", b"cd rust-test/nested\n"),
        (PROMPT, "shell prompt after changing directories", b"/cat value\n"),
        (output_line, "contents of the test file", None),
        (PROMPT, "shell prompt after cat", b"/cat missing\n"),
        (re.compile(rb"(?:^|\n)cat: cannot open missing\r?\n"), "missing file rejection", None),
        (PROMPT, "shell prompt after missing file", b"/cat value/child\n"),
        (re.compile(rb"(?:^|\n)cat: cannot open value/child\r?\n"), "non-directory component rejection", None),
        (PROMPT, "shell prompt after non-directory component", b"/ln value kept\n"),
        (PROMPT, "shell prompt after linking", b"/ls\n"),
        (re.compile(rb"(?:^|\n)value +2 (\d+) (\d+)\r?\nkept +2 \1 \2\r?\n"),
         "appended hard link after the original entry", None),
        (PROMPT, "shell prompt after listing the appended link", b"/ln value kept\n"),
        (re.compile(rb"(?:^|\n)link value kept: failed\r?\n"), "duplicate hard link rejection", None),
        (PROMPT, "shell prompt after duplicate link rejection", b"/rm value\n"),
        (PROMPT, "shell prompt after unlinking the original entry", b"/rm /rust-test/nested\n"),
        (re.compile(rb"(?:^|\n)rm: /rust-test/nested failed to delete\r?\n"),
         "rejection of removal with a live entry after a free slot", None),
        (PROMPT, "shell prompt after rejecting non-empty directory removal", b"/ln kept reused\n"),
        (PROMPT, "shell prompt after adding the replacement link", b"/ls\n"),
        (re.compile(rb"(?:^|\n)reused +2 (\d+) (\d+)\r?\nkept +2 \1 \2\r?\n"),
         "replacement link in the earlier free slot", None),
        (PROMPT, "shell prompt after listing the reused slot", b"/rm reused kept\n"),
        (PROMPT, "shell prompt after removing both links", b"cd /\n"),
        (PROMPT, "shell prompt after returning to root", b"rm rust-test/nested\n"),
        (PROMPT, "shell prompt after removing the nested directory", b"ls rust-test/nested\n"),
        (re.compile(rb"(?:^|\n)ls: cannot open rust-test/nested\r?\n"),
         "confirmed removal of the now-empty directory", None),
        (PROMPT, "shell prompt after confirming directory removal", b"rm rust-test\n"),
        (PROMPT, "shell prompt before the filesystem guest checks", b"linkcheck\n"),
        (re.compile(rb"(?:^|\n)XV6_INODE_METADATA_OK\r?\n"), "inode metadata reload and reuse checks", None),
        (re.compile(rb"(?:^|\n)XV6_OPEN_CHECKS_OK\r?\n"), "creation and open checks", None),
        (re.compile(rb"(?:^|\n)XV6_BUFFER_CACHE_OK\r?\n"), "concurrent I/O under buffer cache pressure", None),
        (re.compile(rb"(?:^|\n)XV6_BUFFER_DISK_OK\r?\n"), "committed buffer data after cache eviction", None),
        (re.compile(rb"(?:^|\n)XV6_BLOCK_MAP_OK\r?\n"), "direct and indirect block reuse checks", None),
        (re.compile(rb"(?:^|\n)XV6_IO_CHECKS_OK\r?\n"), "file and pipe I/O checks", None),
        (re.compile(rb"(?:^|\n)XV6_INODE_LIMITS_OK\r?\n"), "inode size limits and EOF checks", None),
        (re.compile(rb"(?:^|\n)XV6_BLOCK_RECLAIM_OK\r?\n"), "block reclamation and reallocation checks", None),
        (re.compile(rb"(?:^|\n)XV6_INODE_CACHE_OK\r?\n"), "inode cache reload and reference checks", None),
        (re.compile(rb"(?:^|\n)XV6_INODE_REFS_OK\r?\n"), "inherited directory and last-reference checks", None),
        (re.compile(rb"(?:^|\n)XV6_LINK_CHECKS_OK\r?\n"), "link count and rollback checks", None),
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
                    try:
                        status = process.wait(timeout=1)
                    except subprocess.TimeoutExpired:
                        raise SmokeFailure(f"QEMU closed its console before {stage}") from None
                    detail = f"signal {-status}" if status < 0 else f"exit status {status}"
                    raise SmokeFailure(f"QEMU stopped before {stage} ({detail})")
                transcript = (transcript + chunk)[-TRANSCRIPT_LIMIT:]
                pending += chunk
                if PANIC.search(pending):
                    raise SmokeFailure("xv6 reported a kernel panic")
                if failure := LINK_CHECK_FAILURE.search(pending):
                    detail = failure.group(1).decode(errors="replace")
                    raise SmokeFailure(f"xv6 filesystem guest check failed: {detail}")
                while match := pattern.search(pending):
                    pending = pending[match.end():]
                    if command is not None:
                        process.stdin.write(command)
                        process.stdin.flush()
                    next_stage = next(stages, None)
                    if next_stage is None:
                        return transcript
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
                return check_shell(process, timeout, boot_marker=boot_marker, usertests=usertests)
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
