"""Compare the Rust memmove helper against xv6-public's string.c on the host."""

import argparse
from dataclasses import dataclass
from pathlib import Path
import random
import shutil
import sys
import tempfile

from translator import positive, run, TranslationError


FIXTURES = Path(__file__).resolve().parent / "fixtures"
DEFAULT_CANDIDATE = FIXTURES.parents[1] / "translation" / "memmove.rs"
XV6_SYMBOLS = ("memset", "memcmp", "memmove", "memcpy", "strncmp", "strncpy", "safestrcpy", "strlen")


@dataclass(frozen=True)
class Case:
    label: str
    data: bytes
    dst: int
    src: int
    length: int

    def encode(self):
        return bytes((len(self.data), self.dst, self.src, self.length)) + self.data


def cases_for(seed, count):
    data = bytes(range(8))
    yield Case("empty buffer", b"", 0, 0, 0)
    yield Case("zero length at end", data, 8, 0, 0)
    yield Case("zero length from end", data, 0, 8, 0)
    yield Case("identical ranges", data, 0, 0, 8)
    yield Case("right overlap", data, 2, 0, 6)
    yield Case("left overlap", data, 0, 2, 6)
    yield Case("adjacent ranges", data, 4, 0, 4)
    yield Case("disjoint ranges", data, 0, 6, 2)

    rng = random.Random(seed)
    for index in range(1, count + 1):
        size = rng.randrange(129)
        dst, src = rng.randrange(size + 1), rng.randrange(size + 1)
        length = rng.randint(0, size - max(dst, src))
        yield Case(f"seed {seed}, case {index}", rng.randbytes(size), dst, src, length)


def checked_run(command, cwd, *, stdin=b""):
    outcome = run(command, cwd, stdin=stdin, timeout=30)
    if outcome.exit_code:
        raise TranslationError(
            f"{command[0]} exited with status {outcome.exit_code}:\n"
            f"{outcome.stderr.decode(errors='replace')}"
        )
    return outcome.stdout


def verify(args):
    cases = list(cases_for(args.seed, args.count))
    payload = b"".join(case.encode() for case in cases)
    with tempfile.TemporaryDirectory(prefix="xv6-memmove-") as directory:
        cwd = Path(directory)
        reference, candidate = cwd / "reference", cwd / "candidate"
        # Keep xv6 symbols separate from libc while compiling the upstream file.
        checked_run(
            [args.cc, "-std=gnu11", "-fno-builtin", "-Wno-pointer-to-int-cast",
             *(f"-D{name}=xv6_{name}" for name in XV6_SYMBOLS),
             args.checkout.resolve() / "string.c", "-c", "-o", "string.o"],
            cwd,
        )
        checked_run([args.cc, FIXTURES / "reference.c", "string.o", "-o", reference], cwd)
        shutil.copyfile(FIXTURES / "candidate.rs", cwd / "candidate.rs")
        shutil.copyfile(args.candidate, cwd / "memmove.rs")
        checked_run([args.rustc, "--edition=2021", "-F", "unsafe-code",
                     "candidate.rs", "-o", candidate], cwd)
        expected = checked_run([reference], cwd, stdin=payload)
        actual = checked_run([candidate], cwd, stdin=payload)

    if len(expected) != sum(len(case.data) for case in cases):
        raise TranslationError("xv6 C oracle returned an unexpected number of bytes")
    if len(actual) != len(expected):
        raise TranslationError(f"Rust returned {len(actual)} bytes instead of {len(expected)}")
    offset = 0
    for case in cases:
        end = offset + len(case.data)
        if expected[offset:end] != actual[offset:end]:
            raise TranslationError(
                f"{case.label}: dst={case.dst}, src={case.src}, len={case.length}\n"
                f"input={case.data.hex()}\nC={expected[offset:end].hex()}\nRust={actual[offset:end].hex()}"
            )
        offset = end
    print(f"xv6 memmove passed {len(cases) - args.count} explicit and "
          f"{args.count} seeded cases (seed {args.seed}).")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path, help="xv6-public checkout containing string.c")
    parser.add_argument("--candidate", type=Path, default=DEFAULT_CANDIDATE,
                        help="Rust module implementing the memmove interface")
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--count", type=positive, default=1000)
    parser.add_argument("--cc", default="cc")
    parser.add_argument("--rustc", default="rustc")
    args = parser.parse_args()
    try:
        verify(args)
    except (OSError, TranslationError) as error:
        print(f"xv6 memmove check failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
