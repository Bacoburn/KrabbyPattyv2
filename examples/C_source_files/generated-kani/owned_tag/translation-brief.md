Rust interface
`pub fn parse_tag(line: &[u8]) -> Option<Vec<u8>>` is called by the standalone program’s `main`. The caller supplies a line with the trailing LF removed.

Observable behavior
Consumes a single line from stdin (excluding the newline). Valid input yields exactly that tag value on stdout followed by a newline; exit status 0. Invalid or empty input prints "invalid\n" to stdout; exit status 0. Errors like EOF before data produce "invalid\n"; exit status 0. No stderr output is specified.

Implementation
Validate length: `line` must be in `[5, 21]`. Check prefix `"tag="` via `&line[..4] == b"tag="`. Verify bytes `4..` are printable ASCII (`32..=126`). Use `Vec::from(&line[4..])` to return an owned copy. No concurrency; single-threaded execution.

Boundary cases
- Input shorter than 5 bytes: `None`.
- Prefix not `"tag="`: `None`.
- Value length > 16 (line > 20): `None` due to printable byte constraint or length check.
- Non-printable ASCII in value: `None`.
- Truncated read (EOF without newline): handled as valid if criteria met, but typically stdin provides LF; if absent, logic depends on caller stripping LF.
- Empty input: `None`.
- Overflow in allocation: impossible for max 16 bytes.
