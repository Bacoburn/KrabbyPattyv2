## Rust interface
The standalone program must implement:
```rust
pub fn decode_header(bytes: &[u8]) -> Option<(u16, u32)>
```
The `main` function reads from stdin, passes the byte slice to `decode_header`, and handles the result.

## Observable behavior
Reads up to 6 bytes from stdin. Success (exactly 6 bytes): prints `<category> <sequence>` to stdout followed by a newline, exits 0. Short read (< 6 bytes) with no error: prints "invalid" to stdout, exits 0. Read error (e.g., I/O failure): prints "read failed" to stderr, exits 1. Extra input beyond the first 6 bytes is ignored.

## Implementation
Map C logic using safe Rust. Use `std::io::Read` to read exactly 6 bytes into a `[u8; 6]` buffer. Check length and I/O errors explicitly. For decoding, use `u16::from_be_bytes` on the first two elements for the category and `u32::from_le_bytes` on the last four elements for the sequence. This replaces manual bit-shifting with standard library operations that guarantee correct endianness handling without overflow risks on valid inputs. No concurrency or multiple workers are required; the processing is sequential.

## Boundary cases
Input shorter than 6 bytes results in `decode_header` returning `None`, triggering the "invalid" output and exit code 0. Empty input is treated as a short read. I/O errors during reading must be detected via `Read::read_exact` or similar mechanisms, distinguishing them from EOF conditions to trigger the "read failed" error path. Truncated reads that do not complete the header are invalid, not partial successes.
