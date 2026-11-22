"""Build pinned xv6 x86 with the integrated Rust modules and verify it in QEMU."""

import argparse
from pathlib import Path
import shutil
import sys
import tempfile

from translator import TranslationError, positive, run
from xv6.tests.boot_smoke import SmokeFailure, find_qemu, smoke


UPSTREAM_COMMIT = "eeb7b415dbcb12cc362d0783e41c3d1f44066b17"
TESTS = Path(__file__).resolve().parent
KERNEL = TESTS.parent / "kernel"


def build_command(command, cwd, *, stdin=b""):
    result = run(command, cwd, stdin=stdin, timeout=180)
    if result.exit_code:
        log = (result.stdout + result.stderr).decode(errors="replace")
        raise TranslationError(f"{command[0]} exited with {result.exit_code}:\n{log[-6000:]}")
    return result.stdout


def check_kernel(args, qemu, directory):
    source = build_command(["git", "archive", UPSTREAM_COMMIT], args.checkout.resolve())
    build_command(["tar", "-xf", "-"], directory, stdin=source)
    build_command(["git", "apply", "--unidiff-zero", KERNEL / "string.patch",
                   KERNEL / "fs.patch"], directory)
    for fixture in ("kernel_string_test.c", "kernel_fs_test.c"):
        shutil.copyfile(TESTS / "fixtures" / fixture, directory / fixture)
    kernel = KERNEL
    rust_flags = []
    c_flags = "CC=gcc -Wno-error=array-bounds -Wno-error=infinite-recursion"
    boot_marker = b"XV6_RUST_FS_OK"
    if args.namecmp_candidate:
        # Assemble a trial fs.rs without changing the verified translation.
        kernel = directory / "rust" / "kernel"
        shutil.copytree(KERNEL, kernel)
        translations = kernel.parent / "translation"
        translations.mkdir()
        source_dir = KERNEL.parent / "translation"
        shutil.copyfile(source_dir / "string.rs", translations / "string.rs")
        source = (source_dir / "fs.rs").read_text()
        candidate = args.namecmp_candidate.read_text()
        (translations / "fs.rs").write_text(source + "\n" + candidate)
        build_command(["git", "apply", "--unidiff-zero", KERNEL / "namecmp.patch"], directory)
        rust_flags = ["--cfg", "xv6_rust_namecmp"]
        c_flags += " -DXV6_RUST_NAMECMP"
        boot_marker = b"XV6_RUST_NAMECMP_OK"
    # A freestanding archive includes Rust core for bounds-check failure paths.
    # Build for the 32-bit C ABI and let the kernel linker discard unused code.
    build_command(
        [args.rustc, "--edition=2021", "--target", "i586-unknown-linux-gnu",
         "--crate-type", "staticlib", "-C", "relocation-model=static",
         "-C", "panic=abort", "-C", "opt-level=2",
         *rust_flags, kernel / "lib.rs", "-o", "librust_kernel.a"],
        directory,
    )
    build_command(
        ["make", f"-j{args.jobs}", c_flags, "xv6.img", "fs.img"],
        directory,
    )
    smoke(directory, qemu, args.timeout or (180 if args.usertests else 30),
          boot_marker=boot_marker, usertests=args.usertests)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path, help="xv6-public checkout containing the pinned commit")
    parser.add_argument("--rustc", default="rustc")
    parser.add_argument("--namecmp-candidate", type=Path,
                        help="test a standalone Rust namecmp candidate in the kernel")
    parser.add_argument("--qemu")
    parser.add_argument("--timeout", type=positive, help="console deadline (30s, or 180s with --usertests)")
    parser.add_argument("--usertests", action="store_true", help="also run the xv6 usertests suite")
    parser.add_argument("--jobs", type=positive, default=2)
    args = parser.parse_args()
    try:
        qemu = find_qemu(args.qemu)
        with tempfile.TemporaryDirectory(prefix="xv6-mixed-") as directory:
            check_kernel(args, qemu, Path(directory))
    except (OSError, TranslationError, SmokeFailure) as error:
        print(f"Mixed xv6 kernel check failed: {error}", file=sys.stderr)
        return 1
    print("Mixed xv6 kernel passed: Rust string and skipelem self-tests, shell startup, and echo.")
    if args.namecmp_candidate:
        print("Rust namecmp kernel self-tests passed.")
    if args.usertests:
        print("xv6 usertests reported ALL TESTS PASSED.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
