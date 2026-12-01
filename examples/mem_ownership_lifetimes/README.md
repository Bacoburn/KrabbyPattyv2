# Memory ownership and lifetimes

These 20 standalone C11 programs illustrate four common ownership and
initialization bugs. Each directory contains a C source file, a Rust behavior
contract, and a Kani harness. The Rust translator gets the source and
contract, and the harness checks whether the translated function satisfies the
contract across all `i32` values and `u8` modes.

## Programs

| Issue | Example | Bug in C mode 1 |
| --- | --- | --- |
| Use-after-free | [Deleted record lookup](uaf_lookup/) | A borrowed pointer survives deletion of the record. |
| Use-after-free | [Removed list node](uaf_removed_front/) | The caller reads a node after freeing it. |
| Use-after-free | [Replaced buffer](uaf_replaced_buffer/) | A cursor still points into the previous allocation. |
| Use-after-free | [Closed session](uaf_closed_session/) | A callback uses the context of a freed session. |
| Use-after-free | [Cached field](uaf_cached_field/) | An interior pointer outlives its heap record. |
| Double-free | [Owning pointer and alias](double_free_alias/) | Both pointers release the same allocation. |
| Double-free | [Moved job](double_free_moved_job/) | A helper frees a job before the caller frees it again. |
| Double-free | [Error cleanup](double_free_error_path/) | Error handling releases a report before common cleanup releases it again. |
| Double-free | [List ends](double_free_list_ends/) | Head and tail identify the same singleton node. |
| Double-free | [Shared payload](double_free_shared_payload/) | Two consumers try to release the same payload. |
| Dangling stack pointer | [Return a local](dangling_return_local/) | A helper returns the address of its local value. |
| Dangling stack pointer | [Inner block](dangling_block_value/) | A pointer to a scratch value escapes the block. |
| Dangling stack pointer | [By-value parameter](dangling_parameter_field/) | A helper returns a pointer to a field of its by-value parameter. |
| Dangling stack pointer | [Compound literal](dangling_compound_literal/) | A literal's address survives the enclosing block. |
| Dangling stack pointer | [Output descriptor](dangling_out_parameter/) | A returned descriptor points to a helper's local array. |
| Uninitialized read | [Skipped branch](uninit_branch_total/) | The caller reads a total whose assignment was skipped. |
| Uninitialized read | [Partial record](uninit_partial_record/) | A calculation reads an unwritten struct field. |
| Uninitialized read | [Empty loop](uninit_empty_loop/) | The program reads the last item after zero iterations. |
| Uninitialized read | [Ignored lookup result](uninit_ignored_lookup/) | A failed lookup leaves its output argument unwritten. |
| Uninitialized read | [Empty array slot](uninit_array_slot/) | A valid index selects a slot that was never filled. |

## Run the translator

Run from the repository root with Ollama, Clippy, and Kani available.

```bash
# Translate all 20.
./translate.sh --corpus mem_ownership_lifetimes

# Translate a few examples for a presentation.
./translate.sh --corpus mem_ownership_lifetimes \
  uaf_lookup double_free_alias dangling_return_local uninit_branch_total
```

Passing translations, briefs, and Kani reports go under
`examples/mem_ownership_lifetimes/generated-kani/<example>/`. Rerun the same
command to recheck a saved translation. Use `--attempts 10` for ten attempts
per example, or `--output-dir` to select a fresh destination.

## Demonstrate one example

The C programs take `VALUE MODE`. Mode `0` is the defined C demo path. Mode
`1` contains the intentional bug and has no defined C result. Use the
contract to evaluate the Rust translation on mode `1`. Some repaired paths
retain an owned result, and others represent a missing value and print
`invalid`.

```bash
cc -std=c11 -O0 examples/mem_ownership_lifetimes/uaf_lookup/uaf_lookup.c \
  -o /tmp/uaf_lookup_c
/tmp/uaf_lookup_c 7 0

rustc --edition=2021 \
  examples/mem_ownership_lifetimes/generated-kani/uaf_lookup/uaf_lookup.rs \
  -o /tmp/uaf_lookup_rust
/tmp/uaf_lookup_rust 7 0
/tmp/uaf_lookup_rust 7 1
```

The defined lookup prints `10` in both languages. The repaired Rust lookup
prints `invalid` after the record has been removed. The Kani harness checks
the Rust function's return value. The command-line demo exercises the
wiring around that function.
