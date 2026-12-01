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


GENERATORS = {
    "inventory": inventory_table,
    "grades": grades_table,
}


def render(text, generators=None):
    """Return (new_text, [(name, old, new), ...]) without touching the filesystem."""
    generators = GENERATORS if generators is None else generators
    changes = []

    def replace(match):
        name, current = match.group(1), match.group(2)
        if name not in generators:
            raise SystemExit(f"no generator named {name!r}")
        fresh = generators[name]().strip("\n")
        if fresh != current:
            changes.append((name, current, fresh))
        return f"<!-- generated:{name} -->\n{fresh}\n<!-- /generated -->"

    return BLOCK.sub(replace, text), changes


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
