# Translation Brief

## Rust interface
`pub fn valid_second_byte(lead: u8, next: u8) -> bool` is called internally to validate continuation bytes. It asserts that the `lead` byte is in `0xC2..=0xF4` and checks `next` against range constraints: `0x80..=0xBF` for `C2-DF`, `0xA0..=0xBF` for `E0`, `0x80..=0x9F` for `ED`, `0x90..=0xBF` for `F0`, and `0x80..=0x8F` for `F4`. The public API is a standalone CLI program (not exposed as a lib function).

## Observable behavior
The program reads UTF-8 from stdin until EOF. It outputs the count of valid Unicode scalars to stdout followed by a newline. On success, exit status is 0. If malformed input (overlong, surrogate, invalid continuation) is detected, it prints "invalid" to stderr and exits with status 0. If a read error occurs, it prints "read failed" to stderr and exits with status 1.

## Implementation
Map the C `read_scalar` logic to safe Rust by processing bytes from `std::io::stdin().bytes()`. Use `u32` for scalar accumulation to prevent overflow during shifts. Validate lead bytes using pattern matching or range checks. Continuation bytes are validated via `valid_second_byte` or direct range checks. Check final scalar against `0x10FFFF` and exclude surrogates (`0xD800..=0xDFFF`). No concurrency is required; single-threaded sequential processing suffices. Handle `SIZE_MAX` overflow by checking the count before incrementing, mirroring C behavior.

## Boundary cases
Empty input yields count 0. Truncated multibyte sequences (EOF during continuation) are rejected as invalid. Input with only lead bytes of non-multibyte characters (e.g., `0x80..=0xBF`) is rejected immediately. Surrogate ranges (`D800-DFFF`) must be explicitly excluded. Overflow of the scalar accumulator is prevented by using `u32` and checking bounds before shifting. Input exceeding valid UTF-8 limits or containing non-UTF-8 bytes (if read as invalid) should trigger error paths.
