"""Keep the numbers in a document equal to the numbers in the artifacts.

Two tables in `docs/TRANSLATION_HARNESS.md` are copies of what the inventory and grading tools print,
and hand-copied numbers drift: this document has already carried a denominator that was three runs too
large and a p-value that was typed rather than computed. The tables are therefore generated.

Mark a block with

    <!-- generated:grades -->
    ...table text...
    <!-- /generated -->

and:

    python3 scripts/sync_doc_tables.py docs/TRANSLATION_HARNESS.md --check   # exit 1 on drift
    python3 scripts/sync_doc_tables.py docs/TRANSLATION_HARNESS.md --write   # rewrite in place

Generators read the artifact directories, never the document. Grading is read from the caches beside
each arm, so a check never compiles anything; if a cache is missing the check fails instead of quietly
regenerating a different number.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

import arm_inventory
import grade_table
import contract_gap
import repair_trajectory

DEFAULT_ARTIFACTS = os.environ.get("HERMES_ARM_ARTIFACTS",
                                   "/Users/vansh/Development/_hermes-artifacts/2026-12-0*")

BLOCK = re.compile(r"<!-- generated:([a-z_]+) -->\n(.*?)\n<!-- /generated -->", re.DOTALL)


def inventory_table(artifact_pattern=DEFAULT_ARTIFACTS):
    paths = arm_inventory.summary_paths([artifact_pattern])
    if not paths:
        raise SystemExit(f"no run summaries under {artifact_pattern}")
    arms = [arm_inventory.load_arm(path) for path in paths]
    groups = arm_inventory.group_arms(arms)
    rows = [arm_inventory.row_for(key, group) for key, group in groups.items()]
    return arm_inventory.format_table(rows)


def grades_table(artifact_pattern=DEFAULT_ARTIFACTS):
    records = []
    for path in arm_inventory.summary_paths([artifact_pattern]):
        arm, reason = grade_table.resolve(path)
        if arm is None:
            continue
        cache = arm["summary"].parent / "grade.json"
        if not cache.exists():
            raise SystemExit(f"no cached grade beside {arm['summary']}; run scripts/grade_table.py first")
        records.append({**arm, "grade": grade_table.json.loads(cache.read_text())["grade"]})
    if not records:
        raise SystemExit(f"nothing gradable under {artifact_pattern}")
    return grade_table.format_table(grade_table.aggregate(records))


HEADING = re.compile(r"^(?P<hashes>#{2,3}) (?P<title>.+?)\s*$", re.MULTILINE)
FENCE = re.compile(r"^```.*?^```", re.DOTALL | re.MULTILINE)


def anchor(title):
    """The id GitHub gives a heading: lower case, punctuation dropped, spaces to hyphens."""

    plain = title.replace("`", "").strip().lower()
    kept = "".join(character for character in plain
                   if character.isalnum() or character in " -_")
    return kept.replace(" ", "-")


def toc_block(text):
    """Every `##` and `###` heading in the document, in order, as links.

    A document this size is read by jumping, and a hand-written contents list goes stale on the first
    heading that is renamed. Code fences are blanked first so a `#` comment inside an example cannot be
    mistaken for a heading.
    """

    body = FENCE.sub(lambda match: "\n" * match.group(0).count("\n"), text)
    lines = []
    for match in HEADING.finditer(body):
        title = match.group("title").replace("`", "")
        if title.strip().lower() == "contents":
            continue
        indent = "  " if match.group("hashes") == "###" else ""
        lines.append(f"{indent}- [{title}](#{anchor(match.group('title'))})")
    if not lines:
        raise SystemExit("the document has no headings to list")
    return "\n".join(lines)


TRUNCATION_ARMS = (
    ("2026-12-02-byte-char-doc/doc-24", "without the flag"),
    ("2026-12-02-truncation-salvage/salvage-24b", "with the flag, cap 8000"),
    ("2026-12-02-truncation-salvage/cap3000-24", "with the flag, cap 3000"),
)


def truncation_table(artifact_pattern=DEFAULT_ARTIFACTS):
    """Outcomes per arm, with what the flag salvaged, on the same fixture at the same settings."""

    import json as _json

    root = Path(artifact_pattern).parent
    lines = [("arm", "passed", "build failed", "disagreed with a case", "capped", "salvaged")]
    for relative, label in TRUNCATION_ARMS:
        path = root / relative / "run-summary.json"
        if not path.exists():
            raise SystemExit(f"truncation block cannot read {relative}: no run summary")
        summary = _json.loads(path.read_text())
        tally = summary["tally"]
        salvaged = sum(1 for row in summary.get("rows", []) if row.get("salvaged_from_truncation"))
        lines.append((label, tally.get("passed", 0), tally.get("build_failed", 0),
                      tally.get("reached_grading_failed", 0), tally.get("token_limit", 0), salvaged))
    return markdown_table(lines)


SALVAGE_REPORTS = (
    ("2026-12-02-truncation-salvage/replay-doc-24.json", "doc-24 (context 5a9436de)"),
)


def salvage_table(artifact_pattern=DEFAULT_ARTIFACTS):
    """Verdicts from `replay_salvage.py` over recorded capped replies, one row per capped run."""

    import json as _json

    root = Path(artifact_pattern).parent
    lines = [("arm", "capped", "recovered", "builds", "passes", "no closed program")]
    for relative, label in SALVAGE_REPORTS:
        path = root / relative
        if not path.exists():
            raise SystemExit(f"salvage block cannot read {relative}: run replay_salvage.py --json first")
        report = _json.loads(path.read_text())
        for name, entry in report.items():
            verdicts = [verdict for _, verdict in entry["rows"]]
            recovered = sum(1 for v in verdicts if v != "no single closed block")
            builds = sum(1 for v in verdicts if v.startswith("builds"))
            lines.append((label, entry["capped_runs"], recovered, builds,
                          verdicts.count("builds and passes"), verdicts.count("no single closed block")))
    return markdown_table(lines)


def markdown_table(rows):
    """A pipe table, because a generated block sits in prose and reflows unless it is markdown."""

    header, *body = rows
    out = ["| " + " | ".join(str(cell) for cell in header) + " |",
           "| " + " | ".join("---" for _ in header) + " |"]
    for row in body:
        out.append("| " + " | ".join(str(cell) for cell in row) + " |")
    return "\n".join(out)


CONTEXT_ARMS = (
    ("2026-12-02-length-prefixed-arms/control-24", "b244dc8f (no byte paragraph)"),
    ("2026-12-02-byte-char-doc/doc-24", "5a9436de (byte paragraph)"),
)


def context_table(artifact_pattern=DEFAULT_ARTIFACTS):
    """Per arm: outcomes, plus the two failure signals the byte paragraph is aimed at."""

    import json as _json

    root = Path(artifact_pattern).parent
    rows = [("arm", "runs", "passed", "build failed", "case mismatch", "capped", "E0308 first")]
    for relative, label in CONTEXT_ARMS:
        summary_path = root / relative / "run-summary.json"
        if not summary_path.exists():
            raise SystemExit(f"context block cannot read {relative}: no run summary")
        summary = _json.loads(summary_path.read_text())
        tally = summary["tally"]
        codes = [row.get("first_error_code") for row in summary.get("rows", [])]
        mismatches = 0
        for row in summary.get("rows", []):
            log = Path(row.get("log") or "")
            if log.exists() and "Translation failed: case" in log.read_text(errors="replace"):
                mismatches += 1
        rows.append((label, len(codes), tally.get("passed", 0), tally.get("build_failed", 0),
                     mismatches, tally.get("token_limit", 0), codes.count("E0308")))
    return markdown_table(rows)


CONTRACT_ARMS = (
    ("2026-12-02-length-prefixed-arms/control-24", "length_prefixed, control"),
    ("2026-12-02-repair-postfix/runs-12", "checked_divide, control"),
    ("2026-12-02-repair-hint/runs-12", "checked_divide, hint"),
)


def contract_table(artifact_pattern=DEFAULT_ARTIFACTS):
    """Of each arm's passing runs, how many exposed the helper its contract named."""

    # The pattern names a set of arm roots; the arms this block reads are named relative to their parent.
    artifact_root = Path(artifact_pattern).parent
    rows = []
    for relative, label in CONTRACT_ARMS:
        row = contract_gap.collect(artifact_root / relative)
        if row is None:
            raise SystemExit(f"contract block cannot read {relative}: no summary, no contract, or no helper name")
        rows.append((label,) + row[1:])
    return contract_gap.format_table(rows)


def hint_table(artifact_pattern=DEFAULT_ARTIFACTS,
               needles=("2026-12-02-repair-postfix", "2026-12-02-repair-hint")):
    """The two arms the repair-hint claim rests on, as rows rather than as numbers in prose."""

    rows = repair_trajectory.collect(artifact_pattern)
    if not rows:
        raise SystemExit(f"no run summaries under {artifact_pattern}")
    return repair_trajectory.format_table(repair_trajectory.arms_table(rows, needles))


def trajectory_table(artifact_pattern=DEFAULT_ARTIFACTS):
    rows = repair_trajectory.collect(artifact_pattern)
    if not rows:
        raise SystemExit(f"no run summaries under {artifact_pattern}")
    table = repair_trajectory.aggregate(rows)
    return repair_trajectory.format_table(table) + "\n\n" + repair_trajectory.shape_sentence(table)


GENERATORS = {
    "inventory": inventory_table,
    "trajectory": trajectory_table,
    "hint": hint_table,
    "contract": contract_table,
    "context": context_table,
    "salvage": salvage_table,
    "truncation": truncation_table,
    "grades": grades_table,
    "toc": toc_block,
}


def call(name, generator, text):
    """A generator that describes the document itself takes its text; the rest read the artifacts."""

    return generator(text) if name == "toc" else generator()


def render(text, generators=None):
    """Return (new_text, [(name, old, new), ...]) without touching the filesystem."""
    generators = GENERATORS if generators is None else generators
    changes = []

    def replace(match):
        name, current = match.group(1), match.group(2)
        if name not in generators:
            raise SystemExit(f"no generator named {name!r}")
        fresh = call(name, generators[name], text).strip("\n")
        if fresh != current:
            changes.append((name, current, fresh))
        return f"<!-- generated:{name} -->\n{fresh}\n<!-- /generated -->"

    rendered = BLOCK.sub(replace, text)
    # A marker whose closing tag is missing (or that has no body at all) is silently skipped by the
    # pattern, which is how one block sat empty while this script reported that every block matched.
    if rendered.count("<!-- generated:") != len(BLOCK.findall(text)):
        raise SystemExit("a generated marker has no matching <!-- /generated --> with a body; "
                         "give the block one placeholder line so it can be rewritten")
    return rendered, changes


def main(argv=None, generators=None):
    parser = argparse.ArgumentParser(description="Check or rewrite generated tables in a document")
    parser.add_argument("document", help="markdown file carrying generated blocks")
    parser.add_argument("--write", action="store_true", help="rewrite drifted blocks in place")
    parser.add_argument("--check", action="store_true", help="accept no drift (the default)")
    arguments = parser.parse_args(argv)

    path = Path(arguments.document)
    text = path.read_text()
    rendered, changes = render(text, generators=generators)
    if not BLOCK.search(text):
        print(f"no generated blocks in {path}", file=sys.stderr)
        return 2
    if not changes:
        print(f"{path}: every generated block matches its source")
        return 0
    for name, old, new in changes:
        print(f"drift in block {name!r}:")
        for line in old.splitlines():
            if line not in new.splitlines():
                print(f"  - {line}")
        for line in new.splitlines():
            if line not in old.splitlines():
                print(f"  + {line}")
    if arguments.write:
        path.write_text(rendered)
        print(f"{path}: {len(changes)} block(s) rewritten")
        return 0
    print(f"{path}: {len(changes)} block(s) drifted; re-run with --write", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
