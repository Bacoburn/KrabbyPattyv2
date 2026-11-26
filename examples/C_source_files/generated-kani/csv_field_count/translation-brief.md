Rust interface
`pub fn csv_step(state: u8, byte: u8) -> Option<(u8, bool)>`. Called in a loop by the standalone program's main function for each byte of the first line. The caller maintains the accumulated `state` and field count, invoking this helper iteratively.

Observable behavior
**Success**: Reads stdin until newline or EOF. Outputs a single integer to stdout representing the number of fields (minimum 1). Exit status 0.
**Input Rejection**: If the input contains malformed quoting (unmatched quotes, quote in unquoted section, etc.), it prints "invalid" to stdout. Exit status 0.
**Errors**: If a read failure occurs on stdin, it prints "read failed" to stderr. Exit status 1.

Implementation
Map C states `FIELD_START`, `UNQUOTED`, `QUOTED`, `AFTER_QUOTE` to Rust enums or u8 constants (0-3). Use `std::io::stdin().bytes()` for safe iteration. Manage state manually in a local variable within the loop, updating via `csv_step` results. The `csv_step` function implements the transition logic: returning `None` triggers immediate rejection. Use `String` or `Vec<u8>` if buffering is needed, but direct byte streaming fits the C pattern. No concurrency required; single-threaded processing.

Boundary cases
**Truncated Quotes**: Input like `a"b` (quote at EOF) results in final state `QUOTED` or `AFTER_QUOTE`, causing "invalid".
**Empty Input**: If no bytes are read and EOF is reached immediately, `bytes == 0` triggers "invalid".
**Length Limit**: Bytes exceeding 1024 trigger "invalid", matching C logic.
**Quoted Commas**: `a,"b,c",d` correctly counts fields by preserving state during quotes.
