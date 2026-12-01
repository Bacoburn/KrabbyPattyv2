#!/usr/bin/env python3
"""Check a candidate against the contract's declared API, without the prover.

Proofs are the real check and they are slow: the same division property is proved in 1.0 s at `i8`
and not proved in 14 minutes at `i32`. A cheap gate that catches the commonest contract failure runs
first. In this corpus, eight of eight candidates produced byte-identical output on all eight cases
while defining no `checked_div_rem` at all, so `--verify-rust` alone reported a translation that
would fail every proof.

Two checks, deliberately deterministic:

  signature  compile the candidate as a library and force a call through the contract's declared
             types. A missing symbol or a wrong type is a compile error: exit 1.
  checked ops  the contract says to use checked division and remainder, so the source has to
             mention a checked operation. This is a source scan, not a proof: exit 2 when absent,
             kept separate from a signature failure so the two counts never merge.

    python3 -B scripts/check_contract.py examples/C_source_files/checked_divide/contract.md \
        --candidate tests/fixtures/checked_divide/reference.rs
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tempfile
from pathlib import Path

SIGNATURE = re.compile(r"^\s*pub\s+fn\s+(\w+)\s*(\([^)]*\))\s*(?:->\s*([^{]+))?", re.MULTILINE)
CHECKED = ("checked_div", "checked_rem", "checked_div_rem")
CHECKED_METHOD = re.compile(r"\.checked_(?:div|rem|div_rem)\s*\(")


def rust_signatures(contract: Path) -> list[tuple[str, str, str]]:
    """The `pub fn` declarations inside the contract's ```rust fences, as (name, params, return)."""
    text = contract.read_text()
    found = []
    for block in re.findall(r"```rust\n(.*?)```", text, re.DOTALL):
        for name, params, returns in SIGNATURE.findall(block):
            found.append((name, params.strip(), (returns or "()").strip()))
    return found


def compile_gate(candidate: Path, signatures: list[tuple[str, str, str]]) -> tuple[bool, str]:
    """Forcing a call through the declared types is a type check, and it costs milliseconds."""
    calls = []
    for name, params, returns in signatures:
        types = [part.split(":")[1].strip() for part in params.strip("()").split(",") if ":" in part]
        arguments = ", ".join(f"x{index}" for index in range(len(types)))
        declarations = "\n".join(f"    let x{index}: {kind} = todo!();" for index, kind in enumerate(types))
        calls.append(f"fn _force_{name}() -> {returns} {{\n{declarations}\n"
                     f"    crate::candidate::{name}({arguments})\n}}")
    harness = ('#![allow(dead_code, unused_variables)]\n'
               '#[path = "candidate.rs"]\nmod candidate;\n' + "\n".join(calls) + "\n")
    with tempfile.TemporaryDirectory(prefix="hermes-contract-") as directory:
        workspace = Path(directory)
        (workspace / "candidate.rs").write_text(candidate.read_text())
        (workspace / "harness.rs").write_text(harness)
        completed = subprocess.run(["rustc", "--edition", "2021", "--crate-type", "lib",
                                    "-F", "unsafe-code", "-o", str(workspace / "out.rlib"),
                                    str(workspace / "harness.rs")],
                                   capture_output=True, text=True, timeout=120)
    if completed.returncode == 0:
        return True, ""
    errors = [line.strip() for line in completed.stderr.splitlines() if line.startswith("error")]
    return False, errors[0] if errors else completed.stderr.strip().splitlines()[-1]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Check a candidate against the contract's declared API.")
    parser.add_argument("contract", help="the fixture's contract.md")
    parser.add_argument("--candidate", required=True, help="the translation to check")
    parser.add_argument("--require-op", action="append", default=[],
                        help="a source token the contract requires (repeatable)")
    arguments = parser.parse_args(argv)

    contract = Path(arguments.contract)
    candidate = Path(arguments.candidate)
    missing = [str(path) for path in (contract, candidate) if not path.is_file()]
    if missing:
        print(f"check_contract.py: error: missing {', '.join(missing)}", file=sys.stderr)
        return 2

    signatures = rust_signatures(contract)
    if not signatures:
        print(f"check_contract.py: error: {contract.name} declares no `pub fn` in a rust fence, "
              f"so there is nothing to check the candidate against", file=sys.stderr)
        return 2

    ok, detail = compile_gate(candidate, signatures)
    names = ", ".join(name for name, _, _ in signatures)
    print(f"{candidate.name}: signature {'present' if ok else 'MISSING'} ({names})"
          + ("" if ok else f"  [{detail}]"))
    if not ok:
        return 1

    # The contract is the source of truth for what it requires. Demanding a checked operation from a
    # contract that never names one made every such candidate a false contract failure: the csv and
    # bitmap fixtures were reported at 0/1 and 0/3 contract passes for a rule their contracts do not
    # state, while the checked_divide fixture was the only one where the rule applied at all.
    named = [token for token in CHECKED if token in contract.read_text()]
    required = arguments.require_op or named
    if not required:
        print(f"{candidate.name}: the contract names no checked operation, "
              f"so the signature is the whole check")
        return 0
    body = candidate.read_text()
    # A substring test was not enough: a candidate that declares `fn checked_div_rem` and divides with
    # `/` contains the token in its own signature, so the rule passed on the declaration alone. The
    # contract asks for the operation to be used, so the check requires a method call.
    used = any(token in body for token in required) if arguments.require_op else bool(CHECKED_METHOD.search(body))
    if not used:
        print(f"{candidate.name}: no {' or '.join(required)} call in the source, which the contract "
              f"requires; the signature compiles but the required operation is absent")
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
