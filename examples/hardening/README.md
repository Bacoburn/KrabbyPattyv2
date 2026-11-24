# C-to-Rust hardening examples

These ten standalone C programs already pass their intended normal, boundary,
and invalid-input cases. Each illustrates an obligation the C code manages
manually, such as preserving ownership across reallocation or tracking which
bytes were received. The translation brief asks how Rust can enforce more of
that obligation through its types or standard library while preserving the
specified behavior.

Run selected examples from the repository root with Ollama running:

```sh
./bugfix.sh --hardening range_window growing_queue
```

Use `./bugfix.sh --hardening` for all ten. The shortcut uses Ornith for the
brief and Qwen 3.8 for the Rust. Model flags and `--output-dir` can be
overridden in the same way as the bug-fix examples.

The agent validates the C baseline with UBSan in trap mode, which catches
undefined behavior without linking `libubsan`. It then requests the brief and
translation and forbids unsafe code when compiling the Rust. It uses the
first two cases for repair feedback and holds the remaining cases back
until final validation. It saves passing Rust and its brief under
`examples/bugfixes/generated-ornith-qwen38/<example>/` when using the
shortcut.

To recheck a saved translation without model calls:

```sh
python3 -m examples.bugfixes.check --hardening range_window \
  --output-dir examples/bugfixes/generated-ornith-qwen38
```

The fixtures check observable behavior, including boundary handling. Use
the saved brief and Rust source to review ownership, representation, and
synchronization choices.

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

`range_window` supports a Kani proof in place of running the JSON cases.
Install Kani on the machine running the translation agent.

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup
```

Use a separate output directory to generate a candidate with the function
signature in [the contract](range_window/contract.md).

```sh
./bugfix.sh --hardening --kani range_window \
  --output-dir examples/hardening/generated-kani
```

The agent compiles the standalone Rust program and runs the repository's
[proof harness](range_window/proof.rs) against its `sample_window` function.
Kani checks the returned slice, rejection of invalid ranges, and arithmetic
and bounds safety for every pair of signed 64-bit `start` and `count` values.
The harness checks loop unwinding up to its configured bound. A failed proof
can supply counterexamples for translation repair. The proof covers the
function, while input parsing, formatting, and process exit behavior remain
the CLI's responsibility. Run the fixture checker separately to cover those
behaviors.

The agent saves `kani-report.log` beside the Rust source and
`translation-brief.md` after a successful proof. The report includes each
check's status and Kani's final verdict.

Recheck a saved candidate and refresh its report without calling the models.

```sh
./kani-report.sh range_window
```

Omit the example names to recheck all hardening examples with proof harnesses.
Pass `--output-dir` if the translations were saved elsewhere. The script
saves the report for a failed recheck too, including any counterexamples Kani
produces, and returns a nonzero exit status if any selected check fails.
