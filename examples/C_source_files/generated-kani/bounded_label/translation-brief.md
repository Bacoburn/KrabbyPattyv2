Rust interface
Function: `pub fn valid_label(bytes: &[u8]) -> bool`. The main function reads stdin, strips the trailing LF from the first line, passes the resulting bytes to `valid_label`, and prints "invalid" if it returns `false`, or the label itself if `true`.

Observable behavior
Input: First line of stdin (up to 9+ bytes). Output: On success (1–8 valid chars), echoes the label followed by a newline. On invalid length (<1 or >8) or bad characters, prints "invalid" followed by a newline. Exit status is always 0. Empty input results in "invalid".

Implementation
Read stdin up to the first LF or EOF. Handle truncated reads (no LF) and empty input explicitly. In `valid_label`, check length is between 1 and 8 inclusive. Iterate bytes, validating each against ASCII letters, digits, or hyphens using standard library character checks or range comparisons. No concurrency is required.

Boundary cases
Empty input must yield "invalid". Input with >8 valid characters before LF must yield "invalid". Characters outside the allowed set (e.g., underscores, uppercase non-ASCII) must yield "invalid". Input lacking a terminating LF (EOF immediately) should be treated as the first line read so far; if valid length/chars, echo it. Overflow is impossible due to strict length check before echo.
