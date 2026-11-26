## Rust interface
`pub enum Reading { Missing, Temperature(i32), Error(i32) }` and `pub fn decode_reading(tag: i32, payload: Option<i32>) -> Option<Reading>`. The standalone program parses stdin tags/payloads, calls `decode_reading`, and formats results.

## Observable behavior
Input is a decimal integer tag (max 3 digits), optionally followed by a decimal integer payload (max 8 digits). Success prints "missing", "reading <val>", or "error <val>" followed by a newline, exiting 0. Input rejection (invalid tag format, out-of-range tag) or missing required payload prints "invalid" and exits 0. Unrecoverable read errors or overflow are not specified in C's `scanf` behavior but imply non-zero exit in robust implementations; however, per C code, it returns 0 for all handled cases.

## Implementation
Map `enum reading_kind` to `Reading`. Use `i32` for tags/payloads. The C union is replaced by Rust enum variants. `decode_reading` handles the logic: tag 0 yields `Some(Reading::Missing)`; tags 1/2 require `payload` (not None) to yield `Temperature`/`Error`; others or missing payload yield `None`. Use `std::fmt` to format outputs in main based on the `Option<Reading>`.

## Boundary cases
Tag values <0 or >2 are rejected as invalid in C. Payloads exceeding i32 range cause undefined behavior in C's `%d` but should result in rejection or clamping in Rust; use safe parsing (e.g., `str::parse`) to return `None` for invalid payloads. Empty input fails `scanf`, printing "invalid". Truncated reads are handled by `scanf` returning <1.
