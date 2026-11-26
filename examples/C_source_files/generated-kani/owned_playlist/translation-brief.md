Rust interface
`pub fn take_track<T>(tracks: &mut Vec<T>) -> Option<T>` removes and returns the last element, or `None` if empty. The main function calls this to print tracks in reverse order using owned strings (`Vec<String>`).

Observable behavior
Input: An integer count (0–16) via stdin, followed by up to that many single-word titles (max 31 bytes each), separated by whitespace. Output: Titles printed on separate lines in reverse order. On valid input, prints tracks and exits 0. If the count is invalid (<0 or >16), prints "invalid" to stdout and exits 0. If a title fails to read (bad format/non-whitespace separator) or memory allocation fails, prints "invalid" or "allocation failed\n" (to stderr for alloc errors) respectively, stops reading, frees loaded tracks, and exits 1.

Implementation
Replace the C stack array with `Vec<String>`. Use `std::io::stdin` for input parsing. For each title, use `read_word` to extract whitespace-delimited strings, validating length ≤ 31. Use `String::from_utf8_lossy` or direct `String::new()` with `.push_str()`. Since allocation failure is rare in Rust (returns OOM panic or Err in Result-based IO), handle potential `Result::Err` for I/O operations to map to the exit status 1. No manual freeing is needed due to RAII.

Boundary cases
Count exactly 0: prints nothing, exits 0. Count > 16: prints "invalid", exits 0. Title length exactly 32 bytes (violation of %31s limit): treats as invalid or truncates depending on parser; contract implies rejection or strict handling. Truncated input: if fewer titles than count are provided, the C code continues to next iteration which may fail `scanf`, triggering "invalid". Empty lines between titles: handled by `isspace` check implicitly via word parsing logic.
