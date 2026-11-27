Write an implementation handoff for one TinyXXD C-to-Rust module on Linux.
Read the supplied C functions as the behavioral reference. The translator
will receive the same chunk and shared interfaces on its first attempt, and
may receive only this handoff, its candidate, and diagnostics during repairs.
Keep the plan specific to the named chunk. Write Markdown instructions with
concrete Rust types, C symbols, ordered steps, and byte-level details.

## Module interface and state

Repeat the exact Rust signature and list the supplied types, tables, or
modules it needs. Identify what the caller prepares and which state this
module must maintain. Map the used C fields and variables to Rust types.
Keep byte values in u8, EOF separate, indices in usize, and signed seek
arithmetic distinct from wrapping u64 addresses. Explain how to own or
borrow data safely across each operation.

## Implementation steps

Trace each branch of the supplied algorithm in execution order. Include
initial state, loop guards, updates, partial input, and cleanup in
pseudocode where helpful. Give the exact delimiters, widths, byte order,
and terminal sequences for formatting. For decoding, trace how bytes
become nibbles or bits, how state resets, and when output seeks or fills a
gap. For the CLI, enumerate option precedence, accepted prefixes, base-0
number parsing, defaults, file and pipe behavior, and module dispatch.

## Boundary behavior and errors

State how empty input, incomplete rows or groups, limits, wrapped offsets,
and file patches behave where applicable. Trace every relevant failure
path and its Rust error or CLI exit status, output stream, and text. Pay
attention to differences between C branches that appear to implement
the same format.

## Verification notes

Connect the provided check categories to the code paths and invariants
they exercise. Describe the general behavior each check should observe.
Flag conversions, resets, or I/O effects likely to cause a mismatch.
Write implementation instructions only.
