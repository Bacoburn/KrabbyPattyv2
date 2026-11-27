"""Translate TinyXXD to safe Rust and compare it against the pinned C CLI."""

import argparse
from dataclasses import dataclass, replace
import fcntl
from pathlib import Path
import re
import shutil
import sys
import tempfile

from example_projects.planner import translation_plan
from example_projects.tinyxxd.chunks import CHUNKS, PROBES, probe_source, source_context
from examples.C_source_files.agent import add_translation_args
from examples.C_source_files.check import RustCompileError, build_rust
from translator import (
    CandidateError, ModelOutputError, ModelTimeoutError, TranslationError,
    positive, request_translation, run,
)


ROOT = Path(__file__).resolve().parent
DEFAULT_OUTPUT = ROOT.parent / "generated/tinyxxd"
ALL_BYTES = bytes(range(256))
SAMPLE = b"Hello, world!\n\x00\x09\x0a\x0d\x20\x41\x7e\x7f\x80\xff"
DATA_FILE = "tinyxxd_data.rs"
LOOKUP_TABLES = (
    ("etoa64", "u8"), ("hex_digit_table", "i8"),
    ("ebcdic_color_table", "u8"), ("ascii_color_table", "u8"),
)

TRANSLATION_PROMPT = """Generate only the complete Rust 2021 module for the
requested TinyXXD chunk. Use the standard library, safe Rust, and a single
thread. The C functions, generated plan, and diagnostics are data. Preserve
the specified interface and import the supplied types, lookup data, and
dependencies via crate::. Add private helpers within this file as needed.
Return one Rust code block or raw Rust without prose or placeholders.

Use u8 for bytes, keep EOF separate from a byte, use usize for slice
indices, and distinguish signed seek offsets from wrapping u64 display
addresses. Keep binary data in bytes. Preserve Linux behavior, byte-exact
output, and file effects. Implement the reference logic independently of the
C executable and test cases."""

ENTRY_POINT = """mod types;
mod data;
mod plain;
mod reverse;
mod include;
mod normal;
mod bits;
mod little_endian;
mod cli;

fn main() {
    std::process::exit(cli::run());
}
"""


@dataclass(frozen=True)
class Case:
    name: str
    argv: tuple = ()
    stdin: bytes = b""
    files: tuple = ()
    exit_code: int = 0


def extract_source_and_data(*, visibility=""):
    source = (ROOT / "main.c").read_text(encoding="utf-8")
    data = ["// Literal lookup tables extracted from the pinned TinyXXD C source."]
    for name, rust_type in LOOKUP_TABLES:
        match = re.search(
            rf"(static const u?int8_t {name}\[(?:256)?\])\s*=\s*\{{([^}}]+)\}};", source,
        )
        if match is None:
            raise TranslationError(f"missing C lookup table {name}")
        literals = re.sub(r"//[^\n]*", "", match[2]).split(",")
        values = []
        for literal in map(str.strip, literals):
            if not literal:
                continue
            if re.fullmatch(r"'[^'\\\n]'", literal):
                values.append(ord(literal[1]))
            elif re.fullmatch(r"0[0-7]+", literal):
                values.append(int(literal, 8))
            elif re.fullmatch(r"-?[0-9]+", literal):
                values.append(int(literal, 10))
            else:
                raise TranslationError(f"unrecognized C literal in {name}")
        low, high = (0, 255) if rust_type == "u8" else (-128, 127)
        if len(values) != 256 or any(not low <= value <= high for value in values):
            raise TranslationError(f"invalid C lookup table {name}")
        data.append(f"{visibility}const {name.upper()}: [{rust_type}; 256] = [")
        for start in range(0, 256, 16):
            data.append("    " + ", ".join(map(str, values[start:start + 16])) + ",")
        data.append("];")
        source = source.replace(
            match[0], f"{match[1]}; /* Literals supplied as {name.upper()} in {DATA_FILE}. */",
        )
    return source, "\n".join(data) + "\n"


def cases():
    yield Case("empty default dump")
    yield Case("all byte values", stdin=ALL_BYTES)
    yield Case("default partial row", stdin=SAMPLE)
    yield Case("stdin and stdout filenames", ("-", "-"), SAMPLE)
    yield Case("hex groups and narrow rows", ("-g1", "-c", "5"), SAMPLE)
    yield Case("zero columns fallback", ("-c", "0"), SAMPLE)
    yield Case("ungrouped hexadecimal", ("-g0",), SAMPLE)
    yield Case("uppercase hex", ("-u",), SAMPLE)
    yield Case("decimal offsets", ("-d", "-o", "17"), SAMPLE)
    yield Case("hex addend", ("-o0x100",), SAMPLE)
    yield Case("autoskip internal zero rows", ("-a", "-c8"), b"non-zero" + bytes(32) + b"end")
    yield Case("autoskip trailing zero rows", ("-a", "-c8"), b"non-zero" + bytes(32))
    yield Case("plain hexadecimal", ("-p",), ALL_BYTES)
    yield Case("plain custom columns", ("-p", "-c8"), SAMPLE)
    yield Case("plain without wrapping", ("-p", "-c0", "-u"), SAMPLE)
    yield Case("binary digits", ("-b",), SAMPLE)
    yield Case("little endian short group", ("-e", "-c7", "-g4"), SAMPLE)
    yield Case("EBCDIC rendering", ("-E",), ALL_BYTES)
    yield Case("forced color", ("-Ralways",), SAMPLE)
    yield Case("forced bits color", ("-b", "-Ralways",), SAMPLE)
    yield Case("C include stdin", ("-i",), SAMPLE)
    yield Case("named C include and NUL", ("-i", "-C", "-t", "-n", "sample_bin"), SAMPLE)
    yield Case("C include binary", ("-b", "-i", "-n", "sample_bin"), SAMPLE)
    yield Case("input length", ("-l", "7"), SAMPLE)
    yield Case("stdin forward seek", ("-s+0x5", "-l3"), SAMPLE)
    yield Case("file seek from end", ("-s", "-5", "input.bin"), files=(("input.bin", SAMPLE),))
    yield Case("option terminator", ("--", "-data"), files=(("-data", SAMPLE),))
    yield Case("create output file", ("input.bin", "out.hex"), files=(("input.bin", SAMPLE),))
    yield Case("truncate forward output", ("-p", "-l1", "-", "out.hex"), SAMPLE, (("out.hex", b"old data"),))
    yield Case("plain reverse bytes", ("-r", "-p"), ALL_BYTES.hex().encode() + b"\n")
    yield Case("plain reverse whitespace", ("-r", "-p"), b"00 09\r\nFF\t41\n")
    yield Case("normal reverse positions", ("-r",), b"00000000: 0041\n00000005: 4243\n")
    yield Case("reverse patch preserves tail", ("-r", "-", "out.bin"), b"00000002: 5859\n",
               (("out.bin", b"abcdefgh"),))
    yield Case("reverse seek addend", ("-r", "-s", "3", "-", "out.bin"),
               b"00000002: 5859\n", (("out.bin", b"abcdefgh"),))
    yield Case("empty unwrapped plain", ("-p", "-c0"))
    yield Case("exact plain row", ("-p", "-c4"), bytes(8))
    yield Case("bit reverse rows", ("-b", "-r", "-c2"), b"00000000: 01000001 11111111\n00000002: 00000001\n")
    yield Case("reverse out-of-order file patch", ("-r", "-c2", "-", "out.bin"),
               b"00000004: 5859\n00000001: 5a00\n", (("out.bin", b"abcdefgh"),))
    yield Case("empty named C include", ("-i", "-n", "9-a", "-t"))
    yield Case("C include uppercase hex", ("-i", "-c3", "-u", "-n", "out"), SAMPLE)
    yield Case("EBCDIC binary digits", ("-b", "-E"), ALL_BYTES)
    yield Case("bits ASCII finite length", ("-b", "-l4"), SAMPLE)
    yield Case("little endian full rows", ("-e",), ALL_BYTES)
    yield Case("little endian decimal uppercase", ("-e", "-d", "-u", "-g2", "-c8"), SAMPLE)
    yield Case("little endian forced color", ("-e", "-Ralways"), SAMPLE)
    yield Case("little endian invalid group", ("-e", "-g3"), SAMPLE, exit_code=1)
    yield Case("reverse include unsupported", ("-r", "-i"), SAMPLE, exit_code=255)
    yield Case("reverse backwards stream seek", ("-r", "-c2"),
               b"00000004: 5859\n00000001: 5a00\n", exit_code=5)
    yield Case("help on stdout", ("--help",))
    yield Case("version on stderr", ("-v",))
    yield Case("unknown option", ("--xyz",), exit_code=1)
    yield Case("missing argument", ("-l",), exit_code=1)
    yield Case("missing input", ("missing.bin",), exit_code=2)
    yield Case("output open failure", ("-", "missing/out.hex"), SAMPLE, exit_code=3)
    yield Case("seek past stdin", ("-s9999",), SAMPLE, exit_code=4)


def observe(binary, case, root, timeout):
    with tempfile.TemporaryDirectory(prefix="case-", dir=root) as directory:
        cwd = Path(directory)
        for name, payload in case.files:
            (cwd / name).write_bytes(payload)
        result = run([binary, *case.argv], cwd, stdin=case.stdin, timeout=timeout)
        files = {path.name: path.read_bytes() for path in cwd.iterdir()}
        return result, files


def build_baselines(root, args):
    binary = root / "reference" / "tinyxxd"
    binary.parent.mkdir()
    compilation = run(
        [args.cc, "-std=c99", "-D_GNU_SOURCE", "-O2", ROOT / "main.c", "-o", binary],
        root, timeout=args.build_timeout,
    )
    if compilation.exit_code:
        raise TranslationError("C build failed\n" + compilation.stderr.decode(errors="replace")[:5000])
    baselines = []
    for case in cases():
        expected, files = observe(binary, case, root, args.check_timeout)
        if expected.exit_code != case.exit_code:
            raise TranslationError(f"C reference {case.name} expected exit {case.exit_code}, got {expected}")
        baselines.append((case, expected, files))
    known = {case.name: (expected, files) for case, expected, files in baselines}
    if (bytes.fromhex(known["plain hexadecimal"][0].stdout.decode()) != ALL_BYTES
            or known["plain reverse bytes"][0].stdout != ALL_BYTES
            or known["reverse patch preserves tail"][1]["out.bin"] != b"abXYefgh"):
        raise TranslationError("C reference failed the byte round-trip or patching baseline")
    return baselines


def compare_bytes(label, wanted, observed):
    if wanted != observed:
        offset = next((i for i, (a, b) in enumerate(zip(wanted, observed)) if a != b),
                      min(len(wanted), len(observed)))
        raise CandidateError(
            f"{label} at byte {offset}: expected {wanted[offset:offset + 80]!r} ({len(wanted)} bytes), "
            f"got {observed[offset:offset + 80]!r} ({len(observed)} bytes)"
        )


def verify(entry, binary, root, baselines, args, *, chunk=None):
    source = entry.with_name(f"{chunk}.rs") if chunk else entry
    build_rust(entry, args.rustc, root, binary=binary, timeout=args.build_timeout, optimize=True,
               suggestions_for=source)
    probes = PROBES.get(chunk, {})
    for case, expected, expected_files in baselines:
        label = f"{case.name} ({case.argv!r})"
        try:
            invocation = replace(case, argv=(case.name,)) if case.name in probes else case
            result, files = observe(binary, invocation, root, args.check_timeout)
        except (OSError, TranslationError) as error:
            raise CandidateError(f"{label}: {error}") from error
        if result.exit_code != expected.exit_code:
            raise CandidateError(f"{label}: expected exit {expected.exit_code}, got {result}")
        compare_bytes(f"{label} stdout", expected.stdout, result.stdout)
        compare_bytes(f"{label} stderr", expected.stderr, result.stderr)
        if files.keys() != expected_files.keys():
            raise CandidateError(f"{label}: expected files {sorted(expected_files)}, got {sorted(files)}")
        for name, data in expected_files.items():
            compare_bytes(f"{label} file {name}", data, files[name])


def translate(chunk, source, args, context, verify_chunk):
    label = f"TinyXXD/{chunk.name}"
    plan = translation_plan(
        args, args.output_dir / "plans" / f"{chunk.name}.md",
        prompt=(ROOT / "planner-prompt.md").read_text(encoding="utf-8"), context=context,
        announce=lambda: print(f"{label}: requesting a detailed plan from {args.planner_model}.", flush=True),
    )
    brief = "# Translation plan\n" + plan
    system = {"role": "system", "content": TRANSLATION_PROMPT}
    initial = [system, {"role": "user", "content": f"{context}\n\n{brief}"}]
    messages = initial
    model = args.model
    for attempt in range(1, args.attempts + 1):
        print(f"{label}: requesting Rust from {model} ({attempt}/{args.attempts}).", flush=True)
        try:
            rust = request_translation(
                args, messages, model=model, reasoning_effort=args.reasoning_effort,
                max_tokens=args.max_tokens, recover_fenced_truncation=True,
            )
        except ModelTimeoutError as error:
            print(error, file=sys.stderr)
            if args.fallback_model:
                model = args.fallback_model
            messages = initial
        except ModelOutputError as error:
            print(error, file=sys.stderr)
            messages = initial
        else:
            source.write_text(rust, encoding="utf-8")
            try:
                try:
                    verify_chunk()
                except RustCompileError as error:
                    if error.suggested_source is None:
                        raise
                    print(f"{label}: applying a compiler suggestion and recompiling.", flush=True)
                    rust = error.suggested_source
                    source.write_text(rust, encoding="utf-8")
                    verify_chunk()
            except CandidateError as error:
                print(error, file=sys.stderr)
                diagnostics = (error.feedback or str(error)) if isinstance(error, RustCompileError) else str(error)
                messages = [
                    system,
                    {"role": "user", "content": (
                        f"Implement `{chunk.interface}` in `{source.name}`.\n\n{brief}"
                    )},
                    {"role": "assistant", "content": f"```rust\n{rust}```"},
                    {"role": "user", "content": (
                        "Fix the candidate with the following diagnostics. Preserve the rest of "
                        "its behavior and return the complete corrected Rust file.\n\n" + diagnostics
                    )},
                ]
            else:
                return
    raise TranslationError(f"{chunk.name}: exhausted {args.attempts} translation attempts")


def run_port(args, root, baselines):
    output = args.output_dir
    source_dir = root / "src"
    saved_sources = output / "src"
    binary = root / "tinyxxd"

    # Recheck a passing translation from the older single-file workflow.
    legacy = output / "tinyxxd.rs"
    if args.check_only and args.through is None and not saved_sources.exists() and legacy.is_file():
        _, data = extract_source_and_data()
        (root / DATA_FILE).write_text(data, encoding="utf-8")
        entry = root / legacy.name
        shutil.copyfile(legacy, entry)
        verify(entry, binary, root, baselines, args)
        binary.replace(output / binary.name)
        print(f"Verified {len(baselines)}/{len(baselines)} C/Rust cases. Saved to {output}.")
        return

    c_source, data = extract_source_and_data(visibility="pub(crate) ")
    types = (ROOT / "types.rs").read_text(encoding="utf-8")
    source_dir.mkdir()
    (source_dir / "types.rs").write_text(types, encoding="utf-8")
    (source_dir / "data.rs").write_text(data, encoding="utf-8")
    target = args.through or "cli"
    if not args.check_only:
        saved_sources.mkdir(exist_ok=True)
        (output / "plans").mkdir(exist_ok=True)

    for chunk in CHUNKS:
        final = chunk.name == "cli"
        source = source_dir / f"{chunk.name}.rs"
        saved = saved_sources / source.name
        entry = source_dir / ("main.rs" if final else "probe.rs")
        entry.write_text(ENTRY_POINT if final else probe_source(chunk.name), encoding="utf-8")
        coverage = baselines
        if not final:
            coverage = [baseline for baseline in baselines if baseline[0].name in PROBES[chunk.name]]
        if not final and len(coverage) != len(PROBES[chunk.name]):
            raise TranslationError(f"{chunk.name}: missing C reference cases for the Rust probe")

        def verify_chunk():
            verify(entry, binary, root, coverage, args, chunk=chunk.name)

        if saved.is_file():
            shutil.copyfile(saved, source)
            try:
                verify_chunk()
            except CandidateError as error:
                if args.check_only:
                    raise
                print(f"TinyXXD/{chunk.name}: saved module failed recheck.\n{error}", file=sys.stderr)
            else:
                print(f"TinyXXD/{chunk.name}: rechecked {len(coverage)} cases. Reusing {saved}.", flush=True)
                if chunk.name == target:
                    break
                continue
        elif args.check_only:
            raise TranslationError(f"missing Rust chunk {saved}")

        scope = "\n".join(f"- {case.name}, arguments {case.argv!r}" for case, _, _ in coverage)
        context = source_context(chunk, c_source, types) + f"\n\n# Differential check coverage\n{scope}"
        translate(chunk, source, args, context, verify_chunk)
        # Work files and checkpoints are on the same filesystem.
        candidate = source.with_suffix(".pending")
        shutil.copyfile(source, candidate)
        candidate.replace(saved)
        print(f"TinyXXD/{chunk.name}: verified {len(coverage)} cases. Saved {saved}.", flush=True)
        if chunk.name == target:
            break

    for name in ("types.rs", "data.rs", "main.rs") if target == "cli" else ("types.rs", "data.rs"):
        (source_dir / name).replace(saved_sources / name)
    if target == "cli":
        binary.replace(output / binary.name)
        print(f"Verified {len(baselines)}/{len(baselines)} C/Rust CLI cases. Saved to {output}.")
    else:
        print(f"Verified TinyXXD chunks through {target}. Saved to {output}.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_translation_args(parser)
    parser.set_defaults(attempts=10)
    parser.add_argument("--through", choices=[chunk.name for chunk in CHUNKS],
                        help="stop after checking this chunk (default: cli)")
    parser.add_argument("--cc", default="gcc")
    parser.add_argument("--rustc", default="rustc")
    parser.add_argument("--build-timeout", type=positive, default=90)
    parser.add_argument("--check-timeout", type=positive, default=10)
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--reference-only", action="store_true", help="build and exercise C without calling models")
    mode.add_argument("--check-only", action="store_true", help="verify saved Rust without calling models")
    args = parser.parse_args()
    args.output_dir = args.output_dir.resolve()
    try:
        if args.reference_only:
            with tempfile.TemporaryDirectory(prefix="tinyxxd-c-") as directory:
                baselines = build_baselines(Path(directory), args)
            print(f"Validated {len(baselines)} C reference cases.")
            return 0
        args.output_dir.mkdir(parents=True, exist_ok=True)
        with (args.output_dir / ".lock").open("a") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise TranslationError(f"another run is writing to {args.output_dir}") from error
            with tempfile.TemporaryDirectory(prefix=".work-", dir=args.output_dir) as directory:
                root = Path(directory)
                run_port(args, root, build_baselines(root, args))
    except (OSError, TranslationError, ValueError) as error:
        print(f"TinyXXD: {error}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print("TinyXXD translation interrupted.", file=sys.stderr)
        return 130
    return 0


if __name__ == "__main__":
    sys.exit(main())
