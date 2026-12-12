# C-to-Rust hardening examples

Each standalone C program illustrates an obligation the C code manages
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
| [Parallel sum](parallel_sum/) | Keep borrowed array halves and per-worker results valid until join. | Use scoped threads with slices and return each subtotal from its worker. |
| [Atomic work index](atomic_work_index/) | Assign each array slot to exactly one worker and join before reading it. | Use `AtomicUsize` for work claims and collect results through worker returns or a channel. |
| [Producer and consumer](producer_consumer/) | Maintain a ring buffer and wait on condition variables with the mutex held. | Use a bounded `sync_channel`. |
| [Remove span](remove_span/) | Validate a byte range and shift the overlapping suffix, including the NUL. | Use a byte vector and remove a checked range with `drain`. |
| [Bitmap flags](bitmap_flags/) | Bound each ID before shifting a bit into a 64-bit mask. | Validate the ID or use a checked shift before modifying the bitset. |
| [Byte-order record](byte_order_record/) | Read the entire header and decode fields in the correct byte order. | Use `read_exact`, `u16::from_be_bytes`, and `u32::from_le_bytes`. |
| [CSV field count](csv_field_count/) | Keep quoting state consistent across commas, doubled quotes, and line endings. | Use a state enum and match on each input byte. |
| [Run-length encoding](run_length_encode/) | Distinguish EOF from all byte values and keep each run count within 255. | Use a buffered byte reader and track the pending run with `Option`. |
| [Checked invoice](checked_invoice/) | Validate decimal arguments and guard multiplication before formatting cents. | Parse integers and use `checked_mul`. |
| [File line statistics](file_line_stats/) | Close the file on every path and distinguish read errors from EOF. | Use an owned `File` and buffered reads returning `Result`. |
| [Word frequency](word_frequency/) | Bound word storage and keep counts in first-seen order. | Use owned words, a lookup table, and a vector for insertion order. |
| [Stable scores](stable_scores/) | Compare records without subtraction overflow and preserve tie order. | Use stable sorting by a descending score key. |
| [Owned playlist](owned_playlist/) | Track and free every initialized string after a partial read or allocation failure. | Use a `Vec<String>` and let ownership handle cleanup. |
| [Finite mean](finite_mean/) | Detect conversion errors and keep nonfinite values out of the calculation. | Parse with `Result` and check that each value is finite and in range. |
| [UTF-8 scalar count](utf8_scalar_count/) | Validate continuation bytes and Unicode scalar ranges. | Validate UTF-8 and count `char` values. |
| [Checked product](checked_product/) | Guard multiplication overflow before computing it. | Use checked multiplication and return `None` when the product does not fit. |
| [Checked divide](checked_divide/) | Reject a zero divisor and `INT_MIN / -1` before dividing. | Use checked division and remainder and return `None` when either traps. |

Compile and run an example directly in C from the repository root.

```sh
cc -std=c11 -Wall -Wextra -Werror -pthread \
  examples/C_source_files/producer_consumer/producer_consumer.c -o producer_consumer
printf '6\n' | ./producer_consumer
```

## Translate an example

Install Clippy in the Rust toolchain used to run the script.

```sh
rustup component add clippy
```

With Ollama running and Kani available, select an example by directory name.

```sh
./translate.sh parallel_sum
```

Pass multiple names to run a subset in one batch. Separate them with spaces
or commas. To run the whole corpus except for specific examples, use `--exclude`.

```sh
./translate.sh parallel_sum bitmap_flags
./translate.sh --exclude range_window,atomic_work_index
```

The script defaults to `qwen4:35b-a3b` for both the translation brief and
Rust generation. When using Ollama, this model requires version 0.40.21 or
newer. Override the models with `--planner-model` and `--model`.

The planner writes a step-by-step implementation brief. It covers the Rust
interface, exact command-line behavior, C control flow, ownership and safety
decisions, and verification cases. The translator receives the brief along
with the original C and Rust contract for both generation and repair.
`--planner-max-tokens` sets the planner's output cap and defaults to 4,096
tokens. Inspect the saved `translation-brief.md` after a translation passes.

For Ollama on a custom port, export `OLLAMA_HOST` in the shell running the
script. For example, `OLLAMA_HOST=127.0.0.1:11435` selects
`http://127.0.0.1:11435/v1`. `--endpoint` and `TRANSLATOR_ENDPOINT` take
precedence over `OLLAMA_HOST`.

The script uses `clippy-driver` to compile and lint each Rust translation with
unsafe code forbidden. Candidates that pass compilation and lint checks proceed
to Kani. A blocking lint on a new candidate uses one translation attempt.
A passing translation saves the source, brief, and report
under `examples/C_source_files/generated-kani/<example>/`. Rerun the same
command to skip verified examples and continue failed or incomplete ones.
The runner rechecks saved candidates with missing, stale, or failed reports
before requesting a new translation. If a replacement passes, the previous
output is saved under `.previous/` inside the output directory. Use
`--output-dir` to select another location.

Kani has a 120-second deadline per proof. If a new candidate compiles and its
proof times out, the runner saves it under `.pending/`. Rerun with a larger
`--kani-timeout` or use `--kani-solver` to check the same candidate with
another solver. For `checked_divide`, use Z3 with its executable on your
`PATH`.

```sh
./translate.sh checked_divide --kani-solver z3
```

## Static verification with Kani

Each bundled example has a `contract.md` and `proof.rs`. The contract states
the Rust interface and what the harness checks. Install Kani on the machine
running the translation agent.

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup
```

With Ollama running, generate a candidate with the function signature in
[the contract](range_window/contract.md).

```sh
./translate.sh --kani range_window
```

Kani runs by default. The `--kani` flag remains accepted in existing commands.

A failed proof, a Kani timeout, or a run with no proof verdict uses one
translation attempt. The agent sends the diagnostics to the model for repair
while attempts remain. Set the budget with `--attempts` (default five).
Exhausting it exits with an error.

The repository's [proof harness](range_window/proof.rs) checks the translated
`sample_window` function.
Kani checks the returned slice, rejection of invalid ranges, and arithmetic
and bounds safety for every pair of signed 64-bit `start` and `count` values.
The harness checks loop unwinding up to its configured bound. A failed proof
can supply counterexamples for translation repair. This proof covers range
selection logic.

The [atomic work index harness](atomic_work_index/proof.rs) checks a single
claim against the [worker contract](atomic_work_index/contract.md). It checks
every supported count and reachable counter value for one counter increment,
the expected index and square, and exhaustion. Its scope is one call at a
time. Thread scheduling and stdout are outside the proof.

For a saved translation that predates its contract, use a fresh output
directory to generate code with the expected interface.

```sh
./translate.sh --kani atomic_work_index \
  --output-dir examples/C_source_files/generated-kani-atomic
```

After a successful proof, the agent saves `kani-report.log` beside the Rust
source and brief. The report includes each check's status and Kani's final
verdict.

To recheck a saved translation explicitly, run:

```sh
python3 -m examples.C_source_files.check --rustc clippy-driver atomic_work_index
```

Rechecking refreshes `kani-report.log`. A failed recheck saves any
counterexamples Kani produces and exits with a nonzero status.

## Add a C example

Put the source at `examples/C_source_files/<name>/<name>.c` and add a comment
describing its intended behavior. Run `./translate.sh <name>`. If `proof.rs`
is missing, the planning model drafts any missing `contract.md` and writes a
harness beside the source before requesting a Rust translation. The harness
stays fixed across all translation attempts. Supply a `contract.md` yourself
to control the interface and the behavior the generated harness should check.

Generated drafts are marked in the source files and Kani report. Review the
draft contract, its assertions, and the proof bounds before relying on the
result. A passing report establishes the properties expressed in the harness.
