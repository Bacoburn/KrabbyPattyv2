#!/usr/bin/env python3
"""Check the Rust claims in the context document against the local compiler.

The document is prompt text: every sentence in it that a model may act on is a claim, and a wrong claim is
worse than a missing one because the model will follow it. Each entry below pairs a verbatim anchor from
`docs/c11-rust2021-context.txt` with a snippet that settles the claim by compiling or running it. The anchor
is required, so the checks cannot drift away from the document they defend.

Exit status is 1 if any claim fails or any anchor is missing.
"""

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

DOC = Path(__file__).resolve().parent.parent / "docs" / "c11-rust2021-context.txt"

CLAIMS = [
    {
        "id": "checked_div_exists",
        "anchor": "`i32::checked_div` and `i32::checked_rem` exist, are stable, and return `Option<i32>`",
        "snippet": 'fn main() {\n    println!("{:?} {:?}", 7i32.checked_div(2), 7i32.checked_rem(2));\n}\n',
        "stdout": "Some(3) Some(1)",
        "exit_code": 0,
    },
    {
        "id": "checked_div_by_zero_is_none",
        "anchor": "`7.checked_div(2)` is `Some(3)` and `7.checked_rem(2)` is `Some(1)`",
        "snippet": 'fn main() {\n    println!("{:?}", 7i32.checked_div(0));\n}\n',
        "stdout": "None",
        "exit_code": 0,
    },
    {
        "id": "checked_division_of_min_by_minus_one_is_none",
        "anchor": "Use them; do not conclude from",
        "snippet": 'fn main() {\n    println!("{:?}", i32::MIN.checked_div(-1));\n}\n',
        "stdout": "None",
        "exit_code": 0,
    },
    {
        "id": "question_mark_in_main_is_e0277",
        "anchor": "a `?` inside such a `main` is error E0277 and the program does",
        "snippet": 'fn main() {\n    let n: i32 = "7".parse()?;\n    println!("{}", n);\n}\n',
        "compile_error": "E0277",
    },
    {
        "id": "main_may_return_result",
        "anchor": "`fn main() -> Result<(), Box<dyn std::error::Error>>` and end with `Ok(())`",
        "snippet": 'fn main() -> Result<(), Box<dyn std::error::Error>> {\n'
                   '    let n: i32 = "7".parse()?;\n    println!("{}", n);\n    Ok(())\n}\n',
        "stdout": "7",
        "exit_code": 0,
    },
    {
        "id": "overflow_panics_in_debug",
        "anchor": "integer operators panic when they overflow in debug mode",
        "snippet": 'use std::io::Read;\n\nfn main() {\n    let mut s = String::new();\n'
                   '    std::io::stdin().read_to_string(&mut s).unwrap();\n'
                   '    let x: i32 = s.trim().parse().unwrap();\n    println!("{}", x + 1);\n}\n',
        "stdin": "2147483647\n",
        "stderr_contains": "attempt to add with overflow",
        "nonzero_exit": True,
    },
    {
        "id": "char_cast_truncates_to_a_byte",
        "anchor": "the cast takes the low eight bits",
        "snippet": 'fn main() {\n    let c = \'é\';\n    println!("{} {}", c as u8, c.len_utf8());\n}\n',
        "stdout": "233 2",
        "exit_code": 0,
    },
    {
        "id": "char_in_a_byte_slot_is_e0308",
        "anchor": "the diagnostic is `expected u8, found char`",
        "snippet": 'fn main() {\n    let c = \'a\';\n    let byte: u8 = c;\n    println!("{}", byte);\n}\n',
        "compile_error": "E0308",
    },
    {
        "id": "read_bytes_yields_u8",
        "anchor": "`Read::bytes` yields `io::Result<u8>`",
        "snippet": 'use std::io::Read;\n\nfn main() {\n    let mut total: u32 = 0;\n'
                   '    for byte in std::io::stdin().bytes() {\n        total += u32::from(byte.unwrap());\n'
                   '    }\n    println!("{}", total);\n}\n',
        "stdin": "ab",
        "stdout": "195",
        "exit_code": 0,
    },
    {
        "id": "byte_literal_is_a_u8",
        "anchor": "a character written as `b'\\n'` needs no conversion",
        "snippet": 'fn main() {\n    let newline: u8 = b\'\\n\';\n    println!("{}", newline);\n}\n',
        "stdout": "10",
        "exit_code": 0,
    },
    {
        "id": "wrapping_add_does_not_panic",
        "anchor": "wrapping methods such as wrapping_add",
        "snippet": 'fn main() {\n    let x: i32 = i32::MAX;\n    println!("{}", x.wrapping_add(1));\n}\n',
        "stdout": "-2147483648",
        "exit_code": 0,
    },
]


def check_document_anchors(doc_text):
    return [claim["id"] for claim in CLAIMS if claim["anchor"] not in doc_text]


def judge(claim, rustc, work):
    source = work / f"{claim['id']}.rs"
    binary = work / claim["id"]
    source.write_text(claim["snippet"])
    build = subprocess.run([rustc, "--edition", "2021", str(source), "-o", str(binary)],
                           capture_output=True, text=True, timeout=180)
    if "compile_error" in claim:
        ok = build.returncode != 0 and claim["compile_error"] in build.stderr
        return ok, "compiled cleanly" if build.returncode == 0 else build.stderr.splitlines()[0][:120]
    if build.returncode != 0:
        return False, "did not compile: " + build.stderr.splitlines()[0][:120]
    run = subprocess.run([str(binary)], capture_output=True, text=True, timeout=120,
                         input=claim.get("stdin", ""))
    if "stdout" in claim and run.stdout.strip() != claim["stdout"]:
        return False, f"stdout {run.stdout.strip()!r}"
    if "stderr_contains" in claim and claim["stderr_contains"] not in run.stderr:
        return False, f"stderr {run.stderr.strip()[:120]!r}"
    if "exit_code" in claim and run.returncode != claim["exit_code"]:
        return False, f"exit {run.returncode}"
    if claim.get("nonzero_exit") and run.returncode == 0:
        return False, "exited 0, so it did not panic"
    return True, "ok"


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--doc", type=Path, default=DOC)
    parser.add_argument("--rustc", default="rustc")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    rustc = shutil.which(args.rustc)
    doc_text = args.doc.read_text()
    missing = check_document_anchors(doc_text)
    results = []
    with tempfile.TemporaryDirectory(prefix="context-claims-") as directory:
        work = Path(directory)
        for claim in CLAIMS:
            if rustc is None:
                results.append({"id": claim["id"], "ok": False, "detail": "rustc not found"})
                continue
            ok, detail = judge(claim, rustc, work)
            results.append({"id": claim["id"], "ok": ok, "detail": detail})

    if args.json:
        print(json.dumps({"doc": str(args.doc), "missing_anchors": missing, "results": results}, indent=1))
    else:
        for result in results:
            print(f"{'ok  ' if result['ok'] else 'FAIL'} {result['id']:44s} {result['detail']}")
        for anchor_id in missing:
            print(f"FAIL {anchor_id:44s} anchor missing from {args.doc.name}")
    bad = [r for r in results if not r["ok"]]
    if not args.json:
        print(f"\n{len(results) - len(bad)}/{len(results)} claims hold against "
              f"{Path(args.rustc).name} on this machine; {len(missing)} anchor(s) missing")
    return 1 if bad or missing else 0


if __name__ == "__main__":
    sys.exit(main())
