# Multithreaded C examples

These standalone C11 programs use pthreads and accept a count from 0 through
8 on stdin. Each example includes a Rust contract and a harness for checking
worker behavior through Loom or Shuttle.

| Example | Concurrency behavior |
| --- | --- |
| [Atomic counter](atomic_counter/) | Shared increments without lost updates |
| [Mutex total](mutex_total/) | Shared accumulation of weighted values |
| [Split sum](split_sum/) | Two independent tasks and a reduction after joining |
| [Ticket dispenser](ticket_dispenser/) | Three workers claim distinct consecutive tickets |
| [Parallel histogram](parallel_histogram/) | Per-worker bins and deterministic aggregation |
| [Min/max reduction](min_max_reduce/) | Local extrema, including empty worker chunks |
| [Bounded FIFO](bounded_fifo/) | Backpressure, wakeups, and FIFO order |
| [Closing queue](closing_queue/) | Close notification and draining pending items |
| [Parallel first match](parallel_find/) | Search workers agree on the smallest matching index |
| [Atomic publication](atomic_publication/) | Release/acquire visibility of an atomic payload |
| [Paired ledger](paired_ledger/) | Atomicity of a balance check and withdrawal |
| [Ordered locks](ordered_pair/) | Consistent acquisition of two mutexes |
| [Barrier phases](barrier_phases/) | Workers observe the total after all have arrived |
| [Once-initialized cache](once_cache/) | One initialization and consistent results for two readers |
| [Locked work pool](locked_work_pool/) | Three workers claim and process a shared set of jobs |

## Run the C programs

```sh
cc -std=c11 -Wall -Wextra -Werror -pthread \
  examples/multi_thread/bounded_fifo/bounded_fifo.c -o bounded_fifo
printf '5\n' | ./bounded_fifo
```

## Translate and check the Rust

Use Rust with the Clippy component and Cargo. The first check downloads
locked Cargo dependencies. On NERV you can fetch them from Misato before
starting the translation on the allocated worker.

```sh
rustup component add clippy
cargo fetch --locked --manifest-path examples/multi_thread/model/Cargo.toml
```

Run from the repository root with Ollama available. The default planner is
`qwen3.6:35b-a3b` and the default translator is `qwen3-coder:30b`.
Override the translator with `--model`. The script uses the same selection
syntax and attempt budget as `translate.sh`.

```sh
./translate-multi.sh atomic_counter bounded_fifo
./translate-multi.sh atomic_publication --checker both
./translate-multi.sh --checker shuttle --shuttle-iterations 200
```

For each new translation, Qwen3.6 reads the C source, Rust contract and
verification harness. It writes numbered steps for shared state, worker
ownership, thread creation through the runtime shim, synchronization, joins
and schedule-sensitive cases. The translator receives that plan for the
initial candidate and any repairs. The planner's output cap defaults to
4,096 tokens and can be set with `--planner-max-tokens`.

Loom is the default. It explores up to 1,000 schedules per harness input,
with at most two preemptions. Shuttle samples 64 schedules per input by
default and can report replay information for failing schedules. The
`--check-timeout` option sets a time limit per checker invocation.

The agent compiles with Clippy, then checks the candidate against the
repository's harness. Each harness calls the same `compute` function used by
the generated program and checks its result and the number of workers it
starts through the test runtime. A checker failure on new code consumes an
attempt and sends diagnostics back to the translation model. Incomplete or
misformatted model replies also consume an attempt. When a reply hits the
token limit, a complete Rust block still goes through all checks. If a
repair is cut off before the block ends, the next request starts from the
original source, contract, and brief. Use `--max-tokens` to cap the Rust
reply. Otherwise Ollama uses its model settings and loaded context.

Passing candidates are saved as `<example>.rs`, `translation-brief.md`, and
`concurrency-report.log` under `examples/multi_thread/generated/<example>/`.
Run the same command to recheck saved Rust locally. Use `--output-dir` to
select a different location for a fresh translation.

The Rust program uses standard-library synchronization in normal builds.
The test build routes threads and synchronization primitives through the
selected checker. Reports cover the inputs, assertions, and schedules in
the harness. CLI parsing and output formatting are outside that scope.
