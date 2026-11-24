Expose the following Rust interface and use it in the standalone program.

```rust
pub fn take_track<T>(tracks: &mut Vec<T>) -> Option<T>
```

Remove and return the last track, or return None for an empty playlist.
Use this generic helper with owned strings to print tracks in reverse
order. The proof uses symbolic track identities and vector lengths from 0
through 4.
