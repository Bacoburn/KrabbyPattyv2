Rust interface
The contract exposes a single public function: `pub fn run_break(previous: u8, current: u8, count: u8) -> bool`. It must be called by the streaming encoder for each incoming byte.

Observable behavior
The program reads binary data from stdin until EOF. It outputs runs of identical bytes as `<decimal_count> <two-digit-hex-byte>` on stdout, one per line. Runs exceeding 255 bytes are split into chunks of exactly 255. On success, it returns exit status 0. If a write error occurs during printing or flushing, it returns exit status 1 and prints "write failed" to stderr. If stdin read fails (e.g., broken pipe), it returns exit status 1 and prints "read failed" to stderr.

Implementation
Map the C logic using `std::io::BufReader` for efficient reading of bytes via `.read()` or `.bytes()`. Maintain state: `current_byte: Option<u8>`, `run_count: u32`, and a buffer/accumulator for output. For each byte, invoke `run_break`. If it returns `true`, emit the current run (formatting count as decimal and byte as hex) to stdout, reset `run_count` to 1, and update `current_byte`. Handle final flush after EOF. Ensure thread safety if concurrent; otherwise, single-threaded processing is sufficient given the streaming nature. Use `std::io::Write` for output.

Boundary cases
Empty input: No output, exit 0. Single byte: One line output. Byte sequence with no changes: One long run split into 255-byte chunks. Last byte same as previous: Properly flushed at EOF. Read errors: Detected via `ferror` equivalent, triggering error path. Write errors: Triggers immediate exit 1. Overflow of count is impossible here as max is 255 per chunk, but logic handles accumulation correctly up to standard integer limits before flushing.
