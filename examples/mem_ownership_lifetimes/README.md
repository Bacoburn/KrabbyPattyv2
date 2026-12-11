# Memory ownership and lifetimes

These 40 standalone C11 programs illustrate four common ownership and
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
| Use-after-free | [Preserve a cursor across reallocation](uaf_realloc_alias/) | A successful realloc ends the original allocation while a saved interior pointer remains in use. |
| Use-after-free | [Retain a child after deleting its parent](uaf_destroy_tree/) | Destroying a parent releases its child, leaving a separate child view dangling. |
| Use-after-free | [Read a link after releasing its node](uaf_list_successor/) | A removal frees a node before obtaining its successor link. |
| Use-after-free | [Read a message after its consumer finishes](uaf_consumed_message/) | A consumer takes ownership and frees a message while a caller still uses a borrowed view. |
| Use-after-free | [Clear an owner and access its old alias](uaf_null_owner_alias/) | Resetting the owner to NULL leaves a saved pointer to the freed value. |
| Double-free | [Owning pointer and alias](double_free_alias/) | Both pointers release the same allocation. |
| Double-free | [Moved job](double_free_moved_job/) | A helper frees a job before the caller frees it again. |
| Double-free | [Error cleanup](double_free_error_path/) | Error handling releases a report before common cleanup releases it again. |
| Double-free | [List ends](double_free_list_ends/) | Head and tail identify the same singleton node. |
| Double-free | [Shared payload](double_free_shared_payload/) | Two consumers try to release the same payload. |
| Double-free | [Close a handle twice](double_free_close_twice/) | The first close frees a buffer and leaves the handle pointing to it. |
| Double-free | [Copy a struct that owns a buffer](double_free_shallow_copy/) | A shallow struct copy gives both structs the same pointer and both cleanup paths free it. |
| Double-free | [Release a child owned by a container](double_free_nested_cleanup/) | The container destructor frees the child, which the caller also tries to free. |
| Double-free | [Release duplicate entries in a batch](double_free_batch_duplicates/) | A cleanup loop assumes each entry represents a separate allocation. |
| Double-free | [Fall through to a second cleanup](double_free_fallthrough/) | A switch arm frees a value and execution falls through to another arm that frees it again. |
| Dangling stack pointer | [Return a local](dangling_return_local/) | A helper returns the address of its local value. |
| Dangling stack pointer | [Inner block](dangling_block_value/) | A pointer to a scratch value escapes the block. |
| Dangling stack pointer | [By-value parameter](dangling_parameter_field/) | A helper returns a pointer to a field of its by-value parameter. |
| Dangling stack pointer | [Compound literal](dangling_compound_literal/) | A literal's address survives the enclosing block. |
| Dangling stack pointer | [Output descriptor](dangling_out_parameter/) | A returned descriptor points to a helper's local array. |
| Dangling stack pointer | [Keep a loop-local snapshot](dangling_loop_snapshot/) | A pointer to the last iteration's local value is used after its lifetime ends. |
| Dangling stack pointer | [Return a callback with a stack context](dangling_callback_config/) | The returned callback holds a pointer to configuration owned by a finished helper. |
| Dangling stack pointer | [Borrow a variable-length array beyond its block](dangling_vla_view/) | An interior pointer survives the variable-length array it points into. |
| Dangling stack pointer | [Return a self-referential copy](dangling_self_view/) | Returning a struct by value copies an interior pointer into the helper's expired local struct. |
| Dangling stack pointer | [Jump out of a borrowed value's scope](dangling_jump_scope/) | A jump leaves the block before the selected scratch value is dereferenced. |
| Uninitialized read | [Skipped branch](uninit_branch_total/) | The caller reads a total whose assignment was skipped. |
| Uninitialized read | [Partial record](uninit_partial_record/) | A calculation reads an unwritten struct field. |
| Uninitialized read | [Empty loop](uninit_empty_loop/) | The program reads the last item after zero iterations. |
| Uninitialized read | [Ignored lookup result](uninit_ignored_lookup/) | A failed lookup leaves its output argument unwritten. |
| Uninitialized read | [Empty array slot](uninit_array_slot/) | A valid index selects a slot that was never filled. |
| Uninitialized read | [Skip initialization through a switch default](uninit_switch_default/) | The fallback switch arm exits without assigning the result. |
| Uninitialized read | [Read an element after an incomplete copy](uninit_partial_copy/) | Copying one element leaves the second array entry unwritten. |
| Uninitialized read | [Read a field before initializing a heap record](uninit_heap_field/) | A heap allocation is present but one of its fields is never initialized. |
| Uninitialized read | [Read an output after a failed scanf conversion](uninit_scan_result/) | The conversion fails before writing the destination, and its status is ignored. |
| Uninitialized read | [Skip an assignment with short-circuit evaluation](uninit_short_circuit/) | Short-circuiting bypasses the only expression that initializes the result. |

## Run the translator

Run from the repository root with Ollama, Clippy, and Kani available.

```bash
# Translate all 40.
./translate.sh --corpus mem_ownership_lifetimes

# Translate a few examples for a presentation.
./translate.sh --corpus mem_ownership_lifetimes \
  uaf_lookup double_free_alias dangling_return_local uninit_branch_total
```

Passing translations, briefs, and Kani reports go under
`examples/mem_ownership_lifetimes/generated-kani/<example>/`. Rerun the same
command to continue failed or incomplete examples. Use `--attempts 10` for ten attempts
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
