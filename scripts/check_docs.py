#!/usr/bin/env python3
"""Check that the commands in the harness guide would still run.

The guide is instructions, not prose: a reader copies a command and expects it to
work. Two kinds of drift break that quietly. A flag renamed in a parser leaves a
command that argparse rejects after the reader has set everything up, and a
path or notes digest that moved makes the command fail at the point where the
reader cannot tell whether they mistyped it.

This reads `docs/TRANSLATION_HARNESS.md`, takes the fenced shell blocks, and for
each command that names a script in this repository:

  * every long option must appear in that script's own `--help` output;
  * every token with a directory component must exist relative to the row root
    (placeholders such as `<run-summary.json>` and URLs are not paths);
  * a full `--context-sha256` digest must match the notes file the same command
    names.

It only looks at fenced blocks, so digests and paths discussed in prose as
history are not treated as instructions.

Usage:

    python3 scripts/check_docs.py [path/to/guide.md]

Exit status is 0 when every command would run, 1 when any problem is found, and
2 when the guide or the scripts cannot be read.
"""

from __future__ import annotations

import argparse
import hashlib
import re
import shlex
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GUIDE = ROOT / "docs" / "TRANSLATION_HARNESS.md"
NOTES = Path("docs/c11-rust2021-context.txt")
DIGEST = re.compile(r"^[0-9a-f]{64}$")
FENCE = re.compile(r"```(\w*)\n(.*?)```", re.S)
# Deliberately permissive: a misspelt flag such as `--verify_rust` is exactly what this check
# exists to catch, so the pattern must not quietly skip tokens whose spelling is not a valid flag.
OPTION = re.compile(r"^--\S+$")
# Only paths that start at a directory of this checkout are checked. Illustrative names such as
# `input.c` and `/path/to/candidate.rs` are the reader's files, not ours, and a rule that tried to
# resolve them would report placeholders forever.
CHECKED_ROOTS = {"docs", "examples", "tests", "scripts", "targets", "example_projects"}

_help_cache: dict[Path, set[str]] = {}


def fenced_blocks(text: str) -> list[str]:
    """Return the bodies of fenced code blocks, shell blocks first in file order."""
    return [body for _, body in FENCE.findall(text)]


def commands(text: str) -> list[list[str]]:
    """Return each shell command in the guide as a word list.

    A block can hold several commands and each can span lines with a trailing
    backslash, so continuations are joined before splitting. Comments and blank
    lines are dropped; nothing is executed.
    """
    found: list[list[str]] = []
    for body in fenced_blocks(text):
        pending = ""
        for line in body.splitlines():
            stripped = line.rstrip()
            if not pending and (not stripped or stripped.lstrip().startswith("#")):
                continue
            if stripped.endswith("\\"):
                pending += stripped[:-1] + " "
                continue
            pending += stripped
            words = pending.strip()
            pending = ""
            if not words:
                continue
            try:
                found.append(shlex.split(words))
            except ValueError:
                found.append(words.split())
        if pending.strip():
            found.append(pending.split())
    return found


def script_options(script: Path) -> set[str] | None:
    """Return the long options `script --help` advertises, or None if it will not start."""
    if script in _help_cache:
        return _help_cache[script] or None
    try:
        result = subprocess.run([sys.executable, "-B", str(script), "--help"],
                                cwd=ROOT, capture_output=True, text=True, timeout=20)
    except (OSError, subprocess.SubprocessError):
        _help_cache[script] = set()
        return None
    options = {word for word in re.findall(r"--[A-Za-z][A-Za-z0-9-]*", result.stdout)}
    _help_cache[script] = options
    return options or None


def notes_digest(root: Path, path: Path) -> str | None:
    candidate = path if path.is_absolute() else root / path
    try:
        return hashlib.sha256(candidate.read_bytes()).hexdigest()
    except OSError:
        return None


def problems(text: str, root: Path = ROOT) -> list[str]:
    """Return a line for each guide command that would not run as written."""
    found: list[str] = []
    for words in commands(text):
        scripts = [word for word in words
                   if word.endswith(".py") and not word.startswith("-")]
        if not scripts:
            continue
        named = scripts[0]
        script = Path(named)
        resolved = script if script.is_absolute() else root / script
        if not resolved.exists():
            found.append(f"{named}: the guide names this script, but it is not in the checkout")
            continue
        advertised = script_options(resolved)
        if advertised is None:
            found.append(f"{named}: --help does not run, so its commands cannot be checked")
            continue
        for position, word in enumerate(words):
            option = word.partition("=")[0]
            if not OPTION.match(option):
                continue
            if option not in advertised:
                found.append(f"{named}: the guide passes {option}, which {named} does not accept")
            if option == "--context-sha256":
                value = word.partition("=")[2] or (words[position + 1] if position + 1 < len(words)
                                                  else "")
                if DIGEST.match(value):
                    notes = NOTES
                    if "--context-file" in words:
                        index = words.index("--context-file")
                        notes = Path(words[index + 1]) if index + 1 < len(words) else NOTES
                    actual = notes_digest(root, notes)
                    if actual is not None and value != actual:
                        found.append(f"{named}: the guide's --context-sha256 digest {value} is not "
                                     f"the digest of {notes} ({actual})")
        for word in words:
            if (word.startswith("-") or "/" not in word or "://" in word or "<" in word
                    or word.endswith(".py")):
                continue
            relative = Path(word)
            if relative.is_absolute() or relative.parts[0] not in CHECKED_ROOTS:
                continue
            candidate = root / word
            if not candidate.exists():
                found.append(f"{named}: the guide names {word}, which is not in the checkout")
    return found


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0],
                                     allow_abbrev=False)
    parser.add_argument("guide", nargs="?", default=str(GUIDE),
                        help="the guide to check (default: docs/TRANSLATION_HARNESS.md)")
    return parser


def main(argv: list[str] | None = None) -> int:
    guide = Path(build_parser().parse_args(argv).guide)
    try:
        text = guide.read_text()
    except OSError as error:
        print(f"check_docs.py: error: {guide} cannot be read: {error}", file=sys.stderr)
        return 2
    found = problems(text, ROOT)
    for problem in found:
        print(problem)
    if found:
        print(f"{len(found)} problem(s) in {guide.name}", file=sys.stderr)
        return 1
    print(f"every command in {guide.name} uses only options its script accepts, names paths that "
          "exist, and pins the current notes digest.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
