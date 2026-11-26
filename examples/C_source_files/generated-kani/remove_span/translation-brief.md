Rust interface
Function: `pub fn span_end(len: usize, start: usize, count: usize) -> Option<usize>`
The standalone program calls `span_end` with text length, parsed start offset, and count. The result determines if the range `[start, end)` is valid.

Observable behavior
Input: A single line from stdin (max 63 bytes + newline/NUL) followed by two integers. If `fgets` fails or parsing fails, prints "invalid" to stdout and exits 0. If range validation fails, prints "invalid" and exits 0. On success, consumes the specified span, shifts subsequent characters left, and prints the modified text to stdout. Exit status is always 0.

Implementation
Map C's `scanf` parsing to `str.split_whitespace()` or similar safe parsing into `usize`. Use `String` for mutable text handling. Replace `memmove` with safe slice manipulation: validate bounds using `span_end`, then use `copy_within` or slice concatenation (`text[..offset].to_string() + &text[offset+count..]`) to remove the span, ensuring NUL-termination logic (implicit in Rust string encoding) is handled by maintaining valid UTF-8. No threads; single-threaded sequential execution.

Boundary cases
Empty input causes "invalid". Start or count exceeding text length causes "invalid". `start + count` overflow on addition is prevented by `span_end` returning `None`. Non-UTF8 bytes in input result in invalid state or panic if not handled, though contract implies text context. Negative inputs parsed as huge unsigned integers likely trigger invalid range errors.
