#!/usr/bin/env python3
"""Re-fetch every pinned reference source and check what the notes claim about it.

The notes are pinned so an arm can be reproduced offline: a page that changes underneath the
harness changes the experiment, and a claim whose sentence has moved is no longer a citation.
This script re-derives each pin from the network, compares bytes and SHA-256, and re-checks
every recorded claim against the fetched content with whitespace normalized, because the pages
that carry these claims wrap their prose and embed inline markup, so a byte search false-
negatives.

The live audit is separate from the offline unit suite. Run it before recording an arm that
leans on the notes, and whenever the notes change. PDF claims require `pdftotext`; matching
bytes and digest do not substitute for extracting and checking the claims.

Usage:

    python3 scripts/check_pins.py [docs/c11-rust2021-context.sources.json]

Exits 0 when every pin matches its recorded bytes, digest and claims; 1 otherwise.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from html.parser import HTMLParser
from urllib.request import Request, urlopen


class Text(HTMLParser):
    """Collect visible text, skipping script and style bodies."""

    def __init__(self) -> None:
        super().__init__()
        self.parts: list[str] = []
        self.skipping = 0

    def handle_starttag(self, tag, attrs) -> None:
        if tag in ("script", "style"):
            self.skipping += 1

    def handle_endtag(self, tag) -> None:
        if tag in ("script", "style") and self.skipping:
            self.skipping -= 1

    def handle_data(self, data) -> None:
        if not self.skipping:
            self.parts.append(data)

ROOT = Path(__file__).resolve().parents[1]


def normalise(text: str) -> str:
    """Collapse whitespace so a claim matches the text a reader sees, not the page's markup."""
    return re.sub(r"\s+", " ", text)


def fetch(url: str, timeout: int = 60) -> tuple[int, bytes]:
    request = Request(url, headers={"User-Agent": "krabbypatty-harness-pin-check"})
    with urlopen(request, timeout=timeout) as response:
        return response.status, response.read()


def visible_text(html: str) -> str:
    """The text a reader of the page sees, so a claim checks against prose and not markup.

    The sentences the notes quote are split across lines in the page source and interrupted by
    inline code spans, so neither the raw bytes nor a line-by-line grep reaches them; dropping
    the tags and collapsing whitespace does, which is the method the sidecar records.
    """
    collector = Text()
    try:
        collector.feed(html)
    except Exception:
        return ""
    # Concatenate the chunks rather than joining them: a join puts a space before punctuation
    # that follows an inline element, so "the <em>types</em>." would read "types ." and a
    # claim quoted from the page would have to carry the artifact to match.
    return "".join(collector.parts)


def extract(text: bytes, url: str, directory: Path) -> str | None:
    """Return the text a claim is checked against, or None when it cannot be produced.

    HTML is matched against its visible text and PDFs against `pdftotext -layout` output, because
    their claims live inside compressed streams that no byte search can reach.
    """
    if url.endswith(".pdf"):
        binary = subprocess.run(["which", "pdftotext"], capture_output=True, text=True)
        if binary.returncode != 0:
            return None
        temporary = directory / "pinned.pdf"
        temporary.write_bytes(text)
        converted = subprocess.run(["pdftotext", "-layout", str(temporary),
                                    str(directory / "pinned.txt")],
                                   capture_output=True, text=True)
        if converted.returncode != 0:
            return None
        return (directory / "pinned.txt").read_text(errors="replace")
    return visible_text(text.decode("utf-8", errors="replace"))


def check_source(source: dict, directory: Path) -> dict:
    url = source["url"]
    row: dict = {"url": url, "status": "ok", "bytes_match": None, "sha256_match": None,
                 "claims": None, "missing": []}
    try:
        status, body = fetch(url)
    except Exception as error:  # a network failure is reported, never a silent pass
        row["status"] = f"fetch failed: {error}"
        return row
    row["bytes_match"] = len(body) == source["bytes"]
    row["sha256_match"] = hashlib.sha256(body).hexdigest() == source["sha256"]
    text = extract(body, url, directory)
    if text is None:
        return row
    flat = normalise(text)
    missing = [claim for claim in source["claims"] if normalise(claim) not in flat]
    row["claims"] = f"{len(source['claims']) - len(missing)}/{len(source['claims'])}"
    row["missing"] = missing
    return row


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("sidecar", nargs="?",
                        default=str(ROOT / "docs" / "c11-rust2021-context.sources.json"))
    args = parser.parse_args(argv)

    sidecar = json.loads(Path(args.sidecar).read_text())
    notes_path = ROOT / "docs" / sidecar["notes"]["path"]
    notes = notes_path.read_bytes()
    problems = []
    if hashlib.sha256(notes).hexdigest() != sidecar["notes"]["sha256"]:
        problems.append(f"notes sha256: expected {sidecar['notes']['sha256']}, got "
                        f"{hashlib.sha256(notes).hexdigest()}")
    if len(notes) != sidecar["notes"]["bytes"]:
        problems.append(f"notes bytes: expected {sidecar['notes']['bytes']}, got {len(notes)}")
    print(f"notes {notes_path.name}: {len(notes)} bytes, "
          f"sha256 {'matches' if not problems else 'MISMATCH'}")

    rows = []
    with tempfile.TemporaryDirectory() as directory:
        for source in sidecar["sources"]:
            rows.append(check_source(source, Path(directory)))
    for row in rows:
        print(f"  {row['url']}")
        if row["status"] != "ok":
            print(f"    {row['status']}")
            problems.append(f"{row['url']}: {row['status']}")
            continue
        if row["bytes_match"] is not True:
            print(f"    bytes differ: sidecar says one count, the page has another")
            problems.append(f"{row['url']}: bytes differ")
        if row["sha256_match"] is not True:
            print("    sha256 differs")
            problems.append(f"{row['url']}: sha256 differs")
        if row["claims"] is None:
            message = "claims could not be checked: text extraction failed (PDF requires pdftotext)"
            print(f"    {message}")
            problems.append(f"{row['url']}: {message}")
        else:
            print(f"    claims {row['claims']}")
        for missing in row["missing"]:
            print(f"    CLAIM NOT FOUND: {missing[:110]}")
            problems.append(f"{row['url']}: claim not found: {missing[:60]}")
        if row["bytes_match"] and row["sha256_match"] and not row["missing"] \
                and row["claims"] is not None:
            print("    bytes and digest unchanged, every claim still present")

    if problems:
        print(f"\n{len(problems)} problem(s):")
        for problem in problems:
            print(f"  - {problem}")
        return 1
    print(f"\n{len(rows)} pins match their recorded bytes, digests and claims.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())