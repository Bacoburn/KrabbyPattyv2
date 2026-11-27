"""Build and compare the C reference and staged Rust candidate."""

from dataclasses import dataclass
from itertools import zip_longest
import os
from pathlib import Path
import selectors
import shutil
import signal
import subprocess
import time

from translator import CandidateError, TranslationError, run


HERE = Path(__file__).resolve().parent
ENGINE = HERE.parent / "misterqueen"
HANDSHAKE = b"uci\nisready\nquit\n"
EXPECTED_HANDSHAKE = b"id name Mister Queen\nid author Michael Fogleman\nuciok\nreadyok\n"
MATE_CASES = (
    (
        "Fool's mate from FEN",
        b"position fen rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq g3 0 2",
        b"bestmove d8h4",
    ),
    (
        "Fool's mate from moves",
        b"position startpos moves f2f3 e7e5 g2g4",
        b"bestmove d8h4",
    ),
    (
        "Queen mate",
        b"position fen 7k/5Q2/6K1/8/8/8/8/8 w - - 0 1",
        b"bestmove f7g7",
    ),
)


@dataclass(frozen=True)
class Reference:
    bitboards: bytes
    perft_inputs: bytes = b""
    perft_counts: bytes = b""
    handshake: bytes = b""
    mates: tuple = ()


def execute(command, cwd, timeout, label, *, error_type=TranslationError, stdin=b""):
    try:
        result = run(command, cwd, timeout=timeout, stdin=stdin)
    except TranslationError as error:
        raise error_type(f"{label}: {error}") from error
    if result.exit_code:
        diagnostics = (result.stdout[-2000:] + result.stderr[-5000:]).decode(errors="replace")
        raise error_type(f"{label} exited {result.exit_code}\n{diagnostics}")
    return result.stdout


def compare(label, expected, actual, error_type=CandidateError):
    if actual != expected:
        for number, (wanted, observed) in enumerate(
            zip_longest(expected.splitlines(keepends=True), actual.splitlines(keepends=True)), 1
        ):
            if observed != wanted:
                raise error_type(f"{label}, line {number}: expected {wanted!r}, got {observed!r}")


def mate_search(binary, position, timeout, label, error_type):
    """Drive one UCI session until bestmove, then send quit."""
    environment = os.environ.copy()
    environment.pop("TRANSLATOR_API_KEY", None)
    with subprocess.Popen(
        [binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        env=environment, start_new_session=True,
    ) as process:
        try:
            deadline = time.monotonic() + timeout
            process.stdin.write(position + b"\ngo infinite\n")
            process.stdin.flush()
            output = bytearray()
            offset = 0
            with selectors.DefaultSelector() as selector:
                selector.register(process.stdout, selectors.EVENT_READ)
                while True:
                    if not selector.select(max(0, deadline - time.monotonic())):
                        raise error_type(f"{label}: no bestmove after {timeout}s")
                    data = os.read(process.stdout.fileno(), 8192)
                    if not data:
                        raise error_type(f"{label}: engine exited before bestmove: {output[-1000:]!r}")
                    output.extend(data)
                    if len(output) > 1024 * 1024 or time.monotonic() >= deadline:
                        raise error_type(f"{label}: excessive output or no bestmove after {timeout}s")
                    while (end := output.find(b"\n", offset)) != -1:
                        line = bytes(output[offset:end])
                        offset = end + 1
                        if line.startswith(b"bestmove "):
                            process.stdin.write(b"quit\n")
                            process.stdin.flush()
                            process.communicate(timeout=max(0.01, deadline - time.monotonic()))
                            if process.returncode:
                                raise error_type(f"{label}: engine exited {process.returncode} after bestmove")
                            return line
        except (BrokenPipeError, subprocess.TimeoutExpired) as error:
            raise error_type(f"{label}: could not finish the UCI session: {error}") from error
        finally:
            if process.poll() is None:
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                process.wait()


def build_reference(directory, args, *, perft, uci):
    reference = directory / "c"
    shutil.copytree(ENGINE / "src", reference / "src")
    shutil.copyfile(ENGINE / "Makefile", reference / "Makefile")
    execute(["make", "USE_VERSION=false", f"C={args.cc}"], reference, args.build_timeout, "C engine build")
    objects = reference / "build/release"

    def probe(source, name, modules):
        binary = reference / name
        execute(
            [args.cc, "-std=c99", "-Wall", "-Wextra", "-Werror", "-I", reference / "src", source,
             *(objects / f"{module}.o" for module in modules), "-o", binary],
            reference, args.build_timeout, f"C {name} build",
        )
        return binary

    bitboard_binary = probe(HERE / "bitboard_reference.c", "bitboards", ("bb", "util"))
    bitboards = execute([bitboard_binary], reference, args.check_timeout, "C bitboard probe")
    if len(bitboards.splitlines()) != 108697:
        raise TranslationError("C bitboard probe did not produce 108697 reference rows")

    perft_inputs, perft_counts = b"", b""
    if perft:
        perft_binary = probe(
            ENGINE / "misterqueen_perft.c", "perft", ("bb", "board", "gen", "move", "perft", "util"),
        )
        perft_inputs = execute(
            [perft_binary, "--fixtures"], reference, args.check_timeout, "C perft fixtures",
        )
        perft_counts = execute([perft_binary], reference, args.check_timeout, "C perft baseline")

    handshake, mates = b"", ()
    if uci:
        binary = reference / "main"
        handshake = execute([binary], reference, args.check_timeout, "C UCI handshake", stdin=HANDSHAKE)
        compare("C UCI handshake", EXPECTED_HANDSHAKE, handshake, TranslationError)
        mates = tuple(
            mate_search(binary, position, args.check_timeout, f"C {label}", TranslationError)
            for label, position, _ in MATE_CASES
        )
        for (label, _, expected), actual in zip(MATE_CASES, mates):
            compare(f"C {label}", expected, actual, TranslationError)

    return Reference(bitboards, perft_inputs, perft_counts, handshake, mates)


def compile_rust(directory, modules, body, args, *, engine=False):
    root = directory / ("main.rs" if engine else "probe.rs")
    binary = directory.parent / ("misterqueen-rust" if engine else "probe")
    headers = "#![forbid(unsafe_code)]\n#![allow(dead_code, unused_imports)]\n"
    declarations = "".join(f"mod {name};\n" for name in modules)
    root.write_text(headers + declarations + "\n" + body + "\n", encoding="utf-8")
    execute(
        [args.rustc, "--edition=2021", "--color=never", "-F", "unsafe_code", "-O", root, "-o", binary],
        directory, args.build_timeout, "Rust build", error_type=CandidateError,
    )
    return binary


def check_bitboard(directory, modules, reference, args):
    body = (HERE / "bitboard_probe.rs").read_text(encoding="utf-8")
    binary = compile_rust(directory, modules, body, args)
    actual = execute(
        [binary], directory, args.check_timeout, "Rust bitboard probe",
        stdin=reference.bitboards, error_type=CandidateError,
    )
    compare("bitboards and hash keys", reference.bitboards, actual)
    return "108697 C/Rust bitboard, hash-key, and PRNG cases matched."


def check_perft(directory, modules, reference, args):
    body = (HERE / "perft_probe.rs").read_text(encoding="utf-8")
    binary = compile_rust(directory, modules, body, args)
    actual = execute(
        [binary], directory, args.check_timeout, "Rust perft",
        stdin=reference.perft_inputs, error_type=CandidateError,
    )
    compare("perft", reference.perft_counts, actual)
    return "C/Rust perft matched on all four positions.\n" + actual.decode().rstrip()


def check_uci(directory, modules, reference, args):
    body = "fn main() -> std::io::Result<()> { uci::run() }"
    binary = compile_rust(directory, modules, body, args, engine=True)
    handshake = execute(
        [binary], directory, args.check_timeout, "Rust UCI handshake",
        stdin=HANDSHAKE, error_type=CandidateError,
    )
    compare("UCI handshake", reference.handshake, handshake)
    for (label, position, _), expected in zip(MATE_CASES, reference.mates):
        actual = mate_search(binary, position, args.check_timeout, f"Rust {label}", CandidateError)
        compare(label, expected, actual)
    return "C/Rust UCI handshake and all three forced-mate sessions matched."
