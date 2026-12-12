"""Recheck generated hardening examples with Kani and save their reports."""

import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import json
from pathlib import Path
import shutil
import sys
import tempfile

from translator import CandidateError, CommandTimeoutError, TranslationError, positive, run


ROOT = Path(__file__).resolve().parent
DEFAULT_CORPUS = "C_source_files"
CORPORA = (DEFAULT_CORPUS, "mem_ownership_lifetimes", "buf_ptr_str", "arith_and_err")
KANI_REPORT_NAME = "kani-report.log"
KANI_TIMEOUT = 120
DRAFT_PROOF_HEADER = "// Drafted by the planning model from the C source and contract.\n"
KANI_SUCCESS = b"VERIFICATION:- SUCCESSFUL"
KANI_INPUTS = b"Verified Rust and proof SHA-256: "


@contextmanager
def lock_output(output_dir):
    output_dir.mkdir(parents=True, exist_ok=True)
    with (output_dir / ".lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            raise TranslationError(f"another run is using {output_dir}") from error
        yield


def split_example_names(values):
    names = [name.strip() for value in values for name in value.split(",")]
    if "" in names:
        raise ValueError("empty example name in a comma-separated list")
    return list(dict.fromkeys(names))


def select_examples(names, *, exclude=(), root=None):
    root = ROOT if root is None else root
    examples = {
        path.stem: path.parent
        for path in sorted(root.glob("*/*.c"))
        if path.is_file() and path.stem == path.parent.name
    }
    if not examples:
        raise ValueError("no C examples found")
    requested = split_example_names(names)
    excluded = split_example_names(exclude)
    unknown = [name for name in dict.fromkeys(requested + excluded) if name not in examples]
    if unknown:
        raise ValueError(f"unknown example names: {', '.join(unknown)}. "
                         f"Available examples: {', '.join(examples)}")
    skipped = set(excluded)
    selected = [examples[name] for name in (requested or examples) if name not in skipped]
    if not selected:
        raise ValueError("no examples left after applying --exclude")
    return selected


def proof_path(example):
    proof = example / "proof.rs"
    return proof if proof.is_file() else None


class RustCompileError(CandidateError):
    def __init__(self, message, suggested_source, feedback):
        super().__init__(message)
        self.suggested_source = suggested_source
        self.feedback = feedback


class KaniTimeoutError(TranslationError):
    pass


def rust_diagnostics(stderr):
    rendered = []
    errors = []
    for line in stderr.decode(errors="replace").splitlines():
        try:
            diagnostic = json.loads(line)
        except json.JSONDecodeError:
            rendered.append(line)
            continue
        if isinstance(diagnostic, dict):
            rendered.append(diagnostic.get("rendered") or diagnostic.get("message") or line)
            if diagnostic.get("level") == "error":
                errors.append(diagnostic)
    return "\n".join(rendered)[:6000], errors


def compiler_feedback(errors):
    lines = []
    for error in errors:
        span = next((span for span in error.get("spans", []) if span.get("is_primary")), None)
        if span is None:
            continue
        code = (error.get("code") or {}).get("code")
        severity = f"error[{code}]" if code else "error"
        label = span.get("label")
        detail = error["message"] + (f" ({label})" if label else "")
        lines.append(f"line {span['line_start']}, column {span['column_start']}: {severity}: {detail}")
        lines.extend(child["message"] for child in error.get("children", []) if child.get("level") == "help")
    return "\n".join(lines)[:3000]


def suggested_source(candidate, errors):
    # The multithreaded candidate is a module in the checker build. Its
    # local sync import resolves to the selected runtime in either build.
    source = candidate.read_bytes()
    uses_checker_runtime = b"use crate::runtime::" in source
    sync_imports = {}
    for diagnostic in errors:
        code = (diagnostic.get("code") or {}).get("code")
        for child in diagnostic.get("children", []):
            if uses_checker_runtime and code in ("E0412", "E0425", "E0433"):
                for span in child["spans"]:
                    offset = span["byte_start"]
                    replacement = span.get("suggested_replacement") or ""
                    if (
                        span["file_name"] == str(candidate)
                        and 0 <= offset == span["byte_end"] <= len(source)
                        and span.get("suggestion_applicability") == "MaybeIncorrect"
                        and replacement.strip() in (
                            "use crate::sync::Arc;", "use crate::sync::Mutex;", "use crate::sync::Condvar;",
                        )
                    ):
                        import_line = (replacement.strip().replace("crate::sync", "self::sync", 1) + "\n").encode()
                        sync_imports.setdefault(offset, set()).add(import_line)
            # Keep applying ordinary suggestions only when they describe
            # a single, self-contained edit.
            if len(child["spans"]) != 1:
                continue
            span = child["spans"][0]
            replacement = span.get("suggested_replacement")
            if span["file_name"] != str(candidate) or replacement is None:
                continue
            start, end = span["byte_start"], span["byte_end"]
            # rustc marks missing trait imports as MaybeIncorrect even when
            # the proposed edit just brings a standard I/O trait into scope.
            io_trait_import = (
                code == "E0599" and start == end
                and span.get("suggestion_applicability") == "MaybeIncorrect"
                and replacement.strip() in (
                    "use std::io::BufRead;", "use std::io::Read;",
                    "use std::io::Seek;", "use std::io::Write;",
                    "use std::io::IsTerminal;",
                )
            )
            if span.get("suggestion_applicability") != "MachineApplicable" and not io_trait_import:
                continue
            if 0 <= start <= end <= len(source) and source[start:end] != replacement.encode():
                return (source[:start] + replacement.encode() + source[end:]).decode()
    if sync_imports:
        for offset, imports in sorted(sync_imports.items(), reverse=True):
            source = source[:offset] + b"".join(sorted(imports)) + source[offset:]
        return source.decode()
    return None


def build_rust(candidate, rustc, cwd, *, binary=None, timeout=60, optimize=False, suggestions_for=None):
    binary = cwd / "fixed" if binary is None else binary
    optimization = ["-O"] if optimize else []
    try:
        result = run(
            [rustc, "--edition=2021", "--error-format=json", "-F", "unsafe-code",
             *optimization, candidate, "-o", binary], cwd, timeout=timeout,
        )
    except TranslationError as error:
        raise CandidateError(f"{rustc}: {error}") from error
    if result.exit_code:
        rendered, errors = rust_diagnostics(result.stderr)
        raise RustCompileError(f"{rustc} exited {result.exit_code}:\n{rendered}",
                               suggested_source(suggestions_for or candidate, errors), compiler_feedback(errors))


def proof_fingerprint(candidate_source, proof_source):
    return b" ".join(hashlib.sha256(source).hexdigest().encode("ascii")
                     for source in (candidate_source, proof_source))


def has_passing_report(candidate, proof):
    report = candidate.with_name(KANI_REPORT_NAME)
    if not report.is_file():
        return False
    lines = report.read_bytes().splitlines()
    if KANI_SUCCESS not in lines:
        return False
    for line in lines:
        if line.startswith(KANI_INPUTS):
            return line == KANI_INPUTS + proof_fingerprint(candidate.read_bytes(), proof.read_bytes())
    # Reports produced before fingerprints were added still record the verdict.
    return True


def check_kani(candidate, proof, cwd, *, timeout=KANI_TIMEOUT, solver=None):
    report = cwd / KANI_REPORT_NAME
    candidate_source = candidate.read_bytes()
    proof_source = proof.read_bytes()
    provenance = (b"Proof harness drafted by the planning model.\n\n"
                  if proof_source.startswith(DRAFT_PROOF_HEADER.encode("utf-8")) else b"")
    solver_args = ["--solver", solver] if solver else []
    if solver:
        provenance += f"Kani solver: {solver}\n\n".encode("utf-8")
    with tempfile.TemporaryDirectory(prefix="kani-", dir=cwd) as directory:
        workspace = Path(directory)
        (workspace / "candidate.rs").write_bytes(candidate_source)
        (workspace / "proof.rs").write_bytes(proof_source)
        try:
            # Match the edition used to build the standalone translation.
            result = run(
                ["env", "RUSTFLAGS=--edition=2021", "kani", "proof.rs", "--harness", "verify",
                 "--exact", "--output-format=regular",
                 "-Z", "concrete-playback", "--concrete-playback=print", *solver_args],
                workspace, timeout=timeout,
            )
        except CommandTimeoutError as error:
            report.write_bytes(provenance + f"Kani: {error}\n".encode("utf-8"))
            raise KaniTimeoutError(
                f"Kani {error}. The proof is pending. Try a larger --kani-timeout or a different --kani-solver."
            ) from error
        except TranslationError as error:
            report.write_bytes(provenance + f"Kani: {error}\n".encode("utf-8"))
            raise CandidateError(f"Kani: {error}") from error
    passed = result.exit_code == 0 and KANI_SUCCESS in result.stdout.splitlines()
    if passed:
        provenance += KANI_INPUTS + proof_fingerprint(candidate_source, proof_source) + b"\n\n"
    report.write_bytes(provenance + result.stdout + result.stderr)
    if passed:
        return

    failure = (f"Kani exited with status {result.exit_code}." if result.exit_code
               else "Kani finished without a successful proof verdict.")
    stdout = result.stdout.decode(errors="replace")
    stderr = result.stderr.decode(errors="replace")
    _, heading, summary = stdout.rpartition("\nSUMMARY:")
    diagnostics = heading + summary if heading else stdout
    raise CandidateError(f"{failure}\n{diagnostics[-4000:]}{stderr[-2000:]}")


def recheck_example(example, candidate, rustc, proof, *, timeout=KANI_TIMEOUT, solver=None):
    if not candidate.is_file():
        raise TranslationError(f"missing {candidate}. Generate it with ./translate.sh {example.name}")
    with tempfile.TemporaryDirectory(prefix=".kani-", dir=candidate.parent) as directory:
        cwd = Path(directory)
        report = cwd / KANI_REPORT_NAME
        try:
            build_rust(candidate, rustc, cwd)
        except (OSError, TranslationError) as error:
            report.write_text(f"Rust compilation failed before Kani ran.\n{error}\n", encoding="utf-8")
            raise
        else:
            check_kani(candidate, proof, cwd, timeout=timeout, solver=solver)
        finally:
            if report.is_file():
                saved_report = report.replace(candidate.with_name(KANI_REPORT_NAME))
                print(f"{example.name}: saved {saved_report}.", flush=True)


def add_example_args(parser, *, output_dir, default="all"):
    parser.add_argument("examples", metavar="EXAMPLE", nargs="*",
                        help=f"space- or comma-separated example names (default: {default})")
    parser.add_argument("--exclude", action="append", default=[], metavar="EXAMPLE[,EXAMPLE...]",
                        help="skip examples by name (repeatable)")
    parser.add_argument("--output-dir", type=Path, default=output_dir,
                        help="directory for Rust programs, briefs, and verification reports")
    parser.add_argument("--rustc", default="rustc")


def add_verification_args(parser, *, require_proof=False):
    default = "all with Kani proofs" if require_proof else "all"
    add_example_args(parser, output_dir=None, default=default)
    parser.add_argument("--corpus", choices=CORPORA, default=DEFAULT_CORPUS,
                        help="source corpus (default: %(default)s)")
    parser.add_argument("--kani-timeout", type=positive, default=KANI_TIMEOUT,
                        help="seconds allowed per Kani proof (default: %(default)s)")
    parser.add_argument("--kani-solver", choices=("cadical", "kissat", "minisat", "z3", "cvc5", "bitwuzla"),
                        help="override Kani's solver")
    parser.add_argument("--hardening", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--kani", action="store_true", help=argparse.SUPPRESS)


def verification_examples(parser, args, *, require_proof=False):
    root = ROOT if args.corpus == DEFAULT_CORPUS else ROOT.with_name(args.corpus)
    if args.output_dir is None:
        args.output_dir = root / "generated-kani"
    try:
        examples = select_examples(args.examples, exclude=args.exclude, root=root)
        if require_proof:
            proofs = [example for example in examples if proof_path(example) is not None]
            if args.examples and len(proofs) != len(examples):
                missing = ", ".join(example.name for example in examples if example not in proofs)
                raise ValueError(f"no Kani proof harness for {missing}")
            if not proofs:
                raise ValueError("no examples have a Kani proof")
            examples = proofs
        if not shutil.which("kani"):
            raise ValueError("Kani is required. "
                             "Run cargo install --locked kani-verifier and cargo kani setup.")
        if args.kani_solver in ("z3", "cvc5", "bitwuzla") and not shutil.which(args.kani_solver):
            raise ValueError(f"Kani needs the {args.kani_solver} executable on PATH for --kani-solver {args.kani_solver}.")
        return examples
    except ValueError as error:
        parser.error(str(error))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_verification_args(parser, require_proof=True)
    args = parser.parse_intermixed_args()
    examples = verification_examples(parser, args, require_proof=True)

    passed = 0
    output_dir = args.output_dir.resolve()
    try:
        with lock_output(output_dir):
            for example in examples:
                candidate = output_dir / example.name / f"{example.name}.rs"
                try:
                    recheck_example(example, candidate, args.rustc, example / "proof.rs",
                                    timeout=args.kani_timeout, solver=args.kani_solver)
                except (OSError, TranslationError, ValueError) as error:
                    print(f"{example.name}: {error}", file=sys.stderr)
                    continue
                print(f"{example.name}: Kani proof passed.")
                passed += 1
    except (OSError, TranslationError) as error:
        print(error, file=sys.stderr)
        return 1
    print(f"Verified {passed}/{len(examples)} examples with Kani.")
    return int(passed != len(examples))


if __name__ == "__main__":
    sys.exit(main())
