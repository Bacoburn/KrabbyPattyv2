# C-to-Rust hardening examples

Each of these ten standalone C programs illustrates an obligation the C code manages
manually, such as preserving ownership across reallocation or tracking which
bytes were received. The translation brief asks how Rust can enforce more of
that obligation through its types or standard library while preserving the
specified behavior.

| Program | Manual C obligation | Safe Rust approach |
| --- | --- | --- |
| [Bounded label](bounded_label/) | Reserve space for the final NUL and track the occupied bytes. | Use owned bytes or a string with a tracked length and enforce the label limit. |
| [Range window](range_window/) | Validate the start and count before calculating indices. | Use checked offset arithmetic and slice `.get()`. |
| [Growing queue](growing_queue/) | Keep the allocation, length, and capacity consistent across `realloc`. | Use a `Vec` and let its owner clean it up on early exits. |
| [Owned tag](owned_tag/) | Copy a value out of the local input buffer and free it once. | Return an owned `String` or byte buffer. |
| [Linked stack](linked_stack/) | Unlink nodes before freeing them and drain the stack on exit. | Use an owned `Vec` with `push` and `pop`. |
| [Length-prefixed frame](length_prefixed/) | Keep the declared size within capacity and read the full frame. | Validate the length and read exactly into a checked slice. |
| [Grid allocation](grid_allocation/) | Check the dimension product and flatten coordinates within it. | Use checked arithmetic, an owned collection, and checked indexing. |
| [Tagged reading](tagged_reading/) | Keep the union member consistent with the status tag. | Define an enum whose variants carry their own payloads. |
| [Typed callback](typed_callback/) | Pair each callback with a compatible raw context. | Carry the configuration in a typed closure or enum variant. |
| [Locked counter](locked_counter/) | Protect shared writes and keep the mutex alive until both workers join. | Use scoped threads and a `Mutex` guard or an atomic counter. |

## Static verification with Kani

The hardening runner selects examples with Kani proof harnesses.
`range_window` currently has a harness. Install Kani on the machine running
the translation agent.

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup
```

With Ollama running, generate a candidate with the function signature in
[the contract](range_window/contract.md).

```sh
./bugfix.sh range_window
```

The shortcut defaults to Ornith for the brief and Qwen 3.8 for the Rust.
Override them with `--planner-model` and `--model`. Omit the example name to
run every example with a proof harness. The earlier `--hardening --kani`
command continues to work.

The agent forbids unsafe code when compiling the standalone Rust and runs
the repository's [proof harness](range_window/proof.rs) against its
`sample_window` function.
Kani checks the returned slice, rejection of invalid ranges, and arithmetic
and bounds safety for every pair of signed 64-bit `start` and `count` values.
The harness checks loop unwinding up to its configured bound. A failed proof
can supply counterexamples for translation repair. This proof covers range
selection logic.

After a successful proof, the agent saves the Rust source,
`translation-brief.md`, and `kani-report.log` under
`examples/hardening/generated-kani/<example>/` by default. The report
includes each check's status and Kani's final verdict.

Recheck a saved candidate and refresh its report without calling the models.

```sh
./kani-report.sh range_window
```

Omit the example names to recheck all hardening examples with proof harnesses.
Pass `--output-dir` if the translations were saved elsewhere. The script
saves the report for a failed recheck too, including any counterexamples Kani
produces, and returns a nonzero exit status if any selected check fails.
