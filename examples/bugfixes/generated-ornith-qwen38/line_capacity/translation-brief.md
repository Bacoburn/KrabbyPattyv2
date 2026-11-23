**Translation Brief**

**Purpose:** Read exactly one line from stdin (via `fgets`) and echo it to stdout verbatim, including any trailing newline. Long lines are emitted whole (buffered output handles this); a bare EOF should produce no output.

**Input/Output contract:** A single line (arbitrary length) may arrive on stdin. Program prints that line unchanged to stdout and exits 0.

**Defect:** `char field[5]` is only 4 bytes usable plus NUL, so `fgets` truncates long lines to ~4 chars, violating the "emit long lines whole" contract.

**Fix (Rust):** Use a dynamically grown buffer (e.g., `Vec<u8>` / `String`) with no fixed cap so lines of any length are read intact; write bytes directly to stdout without inserting extra newlines.

**Boundary cases:**
- EOF with no input → emit nothing (matches `fgets` returning NULL).
- Preserve exact bytes, including `\r\n` on Windows.
- Do not add a trailing newline if input had none.

Keep output buffered and flush at end for correctness with long lines.
