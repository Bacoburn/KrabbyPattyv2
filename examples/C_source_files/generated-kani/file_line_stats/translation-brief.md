Rust interface
- `pub fn line_stats(bytes: &[u8]) -> (usize, usize)`.
- Called in `main` with the full file contents read from disk.

Observable behavior
- stdin is unused. CLI requires exactly one argument: the filepath.
- On success: stdout prints `<byte_count> <line_count>\n` followed by exit code 0.
- On invalid arguments (argc != 2): stderr prints "invalid", exit code 0.
- On file open/read/close failure: stderr prints specific error messages ("open failed\n", "count overflow\n", "read failed\n", or "close failed\n"), exit code 1.

Implementation
- Replace `fgetc` loop with `bytes.iter()`.
- `bytes` count is the slice length.
- `lines` count logic: count `\n` occurrences, then add 1 if slice is non-empty and does not end with `\n`.
- Use standard library `std::fs::read()` for file I/O. Panic or return Result on IO errors to match exit codes. No manual memory management needed.

Boundary cases
- Empty input (`""`): expects `0 0`. The contract's proof covers lengths 0 through 8, so verify this case explicitly.
- Single line without newline: expects `1 1`.
- Single newline: expects `1 1`.
- Truncated/multibyte UTF-8: handled correctly as raw bytes.
- Large files: Rust `usize` prevents overflow unlike C's `unsigned long long`, but behavior must align with the infinite count assumption of the contract unless bounds are enforced.
