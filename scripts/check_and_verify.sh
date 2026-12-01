#!/bin/sh
# Canonical verification entry point for the C11-to-Rust2021 harness.
#
# Why this exists: ad-hoc verification scripts under hardcoded ephemeral
# scratch paths keep producing stale "verification status" notices, because
# their state is not reproducible and their paths are not portable. This
# script is the single documented way to collect fresh evidence. It has no
# test exclusion, no local skip hack and no shebang workaround: the suite
# exits 0 in practice (verified 2026-11-30), so nothing needs bypassing.
#
# Usage:
#   sh scripts/check_and_verify.sh          # suite + doc checks + pyright if available
#   STRICT_STATIC=1 sh scripts/check_and_verify.sh   # pyright absence = failure
#
# The script refuses to report against a dirty tree, so "verified" always
# means a specific committed state. It never writes outside a mktemp
# directory that it traps and removes.

set -u

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo_root" || exit 1

# shellcheck disable=SC2086
# Intentionally unquoted at the call site: -v and the rest are arguments to
# python3, so the shell must split them. Quoting the whole string made the
# shell look for a command literally named "python3 -m unittest discover -v".
suite_cmd="${SUITE_CMD:-python3 -m unittest discover -v}"
# SUITE_CMD exists so tests/test_translator.py can exercise this script's refusals end to end
# without faking git or patching the file. Leave it unset for real evidence.

# --- Gate 1: tracked files must be unmodified, so evidence maps to a commit ---
if ! git diff --quiet HEAD -- . 2>/dev/null; then
    echo "REFUSED: tracked files are modified or unstaged."
    echo "Commit (or stash) before collecting verification evidence."
    git status --porcelain -- . | head -20
    exit 1
fi
if ! git diff --cached --quiet 2>/dev/null; then
    echo "REFUSED: staged but uncommitted changes."
    git diff --cached --name-only | head -20
    exit 1
fi
head_rev=$(git rev-parse --short HEAD 2>/dev/null || echo "unknown")
echo "verified commit: $head_rev"
untracked=$(git ls-files --others --exclude-standard -- . 2>/dev/null | head -5)
if [ -n "$untracked" ]; then
    echo "note: untracked files present (they are not graded by this script):"
    echo "$untracked"
fi

# --- Gate 2: run the documented suite, capturing fresh output ---
evidence=$(mktemp "${TMPDIR:-/tmp}/hermes-verify-suite.XXXXXX") || exit 1
trap 'rm -f "$evidence"' EXIT INT TERM

echo "running: $suite_cmd"
if $suite_cmd >"$evidence" 2>&1; then
    suite_status=0
else
    suite_status=$?
fi
echo "--- suite output (tail) ---"
tail -4 "$evidence"
echo "--- end suite output ---"
echo "suite exit: $suite_status  (command: $suite_cmd)"
if [ "$suite_status" -ne 0 ]; then
    echo "REFUSED to report pass: suite failed."
    exit "$suite_status"
fi

# --- Gate 2b: the documentation must agree with the code and with the artifacts ---
# These ran only by hand until now, so a stale table could be committed with a green suite and a clean tree
# (it happened: sync --check failed after the commit had already been made). Each check is skipped when its
# script is absent, so a copy carrying only this shell script still runs.
doc_evidence=$(mktemp "${TMPDIR:-/tmp}/hermes-verify-docs.XXXXXX") || exit 1
trap 'rm -f "$evidence" "$doc_evidence"' EXIT INT TERM
for check in scripts/check_docs.py scripts/check_pins.py scripts/check_context_claims.py; do
    [ -f "$check" ] || continue
    if python3 -B "$check" >"$doc_evidence" 2>&1; then
        echo "$check: ok"
    else
        check_status=$?
        echo "--- $check output ---"
        tail -20 "$doc_evidence"
        echo "REFUSED to report pass: $check failed."
        exit "$check_status"
    fi
done
if [ -f scripts/sync_doc_tables.py ]; then
    artifacts="${HERMES_ARM_ARTIFACTS:-/Users/vansh/Development/_hermes-artifacts/2026-12-0*}"
    # shellcheck disable=SC2086
    # Unquoted on purpose: the default carries a glob that must expand to be tested for existence.
    if ls -d $artifacts >/dev/null 2>&1; then
        if python3 -B scripts/sync_doc_tables.py docs/TRANSLATION_HARNESS.md >"$doc_evidence" 2>&1; then
            echo "scripts/sync_doc_tables.py: every generated block matches its source"
        else
            sync_status=$?
            echo "--- sync_doc_tables output ---"
            tail -20 "$doc_evidence"
            echo "REFUSED to report pass: a generated table drifted from its source."
            exit "$sync_status"
        fi
    else
        echo "sync_doc_tables: skipped (no artifact root at ${artifacts})"
    fi
fi

# --- Gate 3: static analysis, only if the toolchain is actually present ---
# pyright-cli is NOT installed in this environment and `npx --offline` fails
# (no npm registry cache). Recorded 2026-11-30. The config below pins pyright's
# arena to the repo root so that if it is ever run here it cannot wander into
# scratch directories and emit false diagnostics. Absence is a skip by default;
# set STRICT_STATIC=1 to make it a failure.
static_evidence=$(mktemp "${TMPDIR:-/tmp}/hermes-verify-static.XXXXXX") || exit 1
trap 'rm -f "$evidence" "$doc_evidence" "$static_evidence"' EXIT INT TERM
if command -v pyright >/dev/null 2>&1; then
    if pyright -P docs/pyrightconfig.json -p . ./translator.py >"$static_evidence" 2>&1; then
        echo "pyright exit: 0 (command: pyright -P docs/pyrightconfig.json -p . ./translator.py)"
    else
        pyright_status=$?
        echo "--- pyright output (head 40) ---"
        head -40 "$static_evidence"
        echo "pyright exit: $pyright_status"
        exit "$pyright_status"
    fi
else
    echo "pyright not installed: skipped (static analysis unavailable in this environment)."
    if [ "${STRICT_STATIC:-0}" = "1" ]; then
        echo "REFUSED: STRICT_STATIC=1 and pyright is unavailable."
        exit 1
    fi
fi

echo
# The commit label must describe the tree the suite actually ran against. It moved once mid-run
# (an amend while the suite was going), and the run then reported PASS at a commit whose tree had
# already been replaced.
final_rev=$(git rev-parse --short HEAD 2>/dev/null || echo "unknown")
if [ "$final_rev" != "$head_rev" ]; then
    echo "REFUSED to report pass: HEAD moved from $head_rev to $final_rev while the suite ran."
    echo "Re-run against one commit."
    exit 1
fi

# Report the count the suite itself printed, never a remembered number.
# A hardcoded total silently lied when the suite grew from 51 to 52 tests.
ran_count=$(sed -n 's/^Ran \([0-9][0-9]*\) test.*/\1/p' "$evidence" 2>/dev/null | tail -1)
if [ -z "$ran_count" ]; then
    # An unreadable count used to fall through to "suite green". That is how a run whose output
    # file had already been deleted by a trap still reported a pass, with no tests counted.
    echo "REFUSED to report pass: the suite printed no readable \"Ran N tests\" line."
    echo "--- suite output (head 20) ---"
    head -20 "$evidence" 2>/dev/null
    exit 1
fi
echo "VERIFICATION PASSED at $head_rev: suite $ran_count tests green, tracked tree clean."
exit 0