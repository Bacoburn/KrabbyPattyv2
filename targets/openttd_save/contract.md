# OpenTTD save-container reconstruction contract

## Scope

Reconstruct the structural front end of an OpenTTD savegame reader. The input
is raw savegame bytes on stdin. The output is a normalized description of the
outer container and chunk directory. This is an isolated component; it does
not load game state, interpret MAP tile data, or implement compression.

Format evidence: OpenTTD `docs/savegame_format.md` and
`src/saveload/saveload.cpp`. The outer container is a 4-byte tag (`OTTD`,
`OTTN`, `OTTZ`, `OTTX`), a big-endian 16-bit version, two legacy bytes, then
the blob. Chunks have a 4-byte tag and a type byte. Riff chunks carry a
24-bit length extended by the high nibble of the type byte. Table chunks
carry a gamma-length header of `(type, gamma key length, UTF-8 key)` pairs.

## Required Rust interface

```rust
pub enum ScanError {
    TruncatedHeader,
    BadTag,
    UnsupportedCompression,
    RiffOutOfBounds,
    BadHeader,
    MissingTerminator,
    UnsupportedChunkType,
}

pub fn scan(bytes: &[u8]) -> Result<String, ScanError>
```

`scan` must not panic, must forbid `unsafe`, and must return one normalized
line per chunk:

| Emitted line | Meaning |
| --- | --- |
| `chunk <8 hex digits> riff <length>` | A Riff chunk and its payload length. |
| `chunk <8 hex digits> table` | A Table chunk. |
| `field <key hex> <type hex>` | One field from a Table header. |
| `records <count>` | Number of Table records found. |
| `end` | Zero chunk tag reached. |

On `Err`, the program prints `error <snake_case variant name>` and exits 0.
Both implementations use the same output grammar, so byte comparison is
meaningful.

## Policy

- `OTTN` is the only supported compression tag. `OTTD`, `OTTZ` and `OTTX`
  produce `unsupported_compression`.
- Array, SparseArray and SparseTable chunks are out of scope and produce
  `unsupported_chunk_type`.
- A truncated outer header produces `truncated_header`. A missing chunk
  terminator produces `missing_terminator`.
- Undefined behavior in the C oracle is not intended functionality. A
  structured Rust rejection on a malformed input that faults C is a security
  win, not a differential failure. `evaluate.py` implements that verdict.
- Passing these cases does not establish equivalence or prove absence of
  vulnerabilities.

## Model-visible boundary

The reconstruction model receives the compiled `save_scan` target, this
interface, and development fixtures only. The C source, held-out fixtures,
scoring script, sanitizer builds and original OpenTTD source stay outside the
model-visible workspace. Record prompts, model identifiers, versions, human
assistance and cost for every run.
