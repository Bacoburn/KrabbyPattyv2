# KrabbyPattyv2

KrabbyPattyv2 translates standalone C11 command-line programs to Rust 2021. Its hardening workflow uses two model stages, checks that the generated Rust compiles as safe Rust, and requires a passing Kani proof. For new C examples, it can draft the contract and harness before translation.

## Run a hardening example

With Ollama, Rust, Clippy, and Kani installed, translate the atomic worker example from the [C corpus](examples/C_source_files/README.md).

```sh
./translate.sh --kani atomic_work_index
```

The translation, brief, and Kani report are saved under `examples/C_source_files/generated-kani/atomic_work_index/`. Run the same command again to recheck a saved translation.

## Translate multithreaded examples

The [pthreads corpus](examples/multi_thread/README.md) includes 15 examples
with Loom and Shuttle harnesses. Use `./translate-multi.sh atomic_counter`
to translate one with Loom, or add `--checker both` to run both checkers.

## Project translation targets

The [Mister Queen project workflow](example_projects/misterqueen_port/README.md)
translates the C chess engine one Rust module at a time. It checks bitboards,
legal move counts, and UCI behavior against the C reference.

The [TinyXXD target](example_projects/tinyxxd/README.md) translates a
single-threaded hex-dump CLI and compares its output and file changes
byte for byte with the C reference.

## Run the standalone translator with your own cases

Use Linux with Python 3.10+, a C compiler with UBSan support such as GCC, and a recent stable Rust compiler. No Python packages are required.

Start an OpenAI-compatible chat-completions server with the model you want to use. Set `TRANSLATOR_ENDPOINT` to its API base, including `/v1` if required. It defaults to `http://127.0.0.1:11434/v1`. If the provider requires authentication, set `TRANSLATOR_API_KEY` securely in your shell. Use the exact model ID advertised by your server.

```sh
python3 translator.py input.c \
  --model '<exact-model-id>' \
  --cases input-cases.json --output input.rs \
  --fuzz-count 100 --seed 42 \
  --int-range -2147483648 2147483647 \
  --int-range -2147483648 2147483647
```

The CLI sends your C source and any repair diagnostics, which can include test inputs and outputs, to the configured model server. It compiles and executes trusted, self-contained source files (the C input and the generated Rust) as local processes. Run both paths in an isolated environment appropriate for executing generated code; a temporary directory and `-F unsafe-code` are not a sandbox.

## Verify a saved candidate offline

```sh
python3 translator.py input.c --cases holdout.json --verify-rust candidate.rs
```

This uses the same compiler and behavioral checks as translation, but never calls a model or writes a new candidate. Add `--json` for a report that grades every case and separates build failures from output mismatches. Add `--dev-cases dev.json` in JSON mode to reject exact stdin reuse across development and holdout before either compiler runs. For version-pinned Rust/C references, `--context-file`, and study design, see the [translation and verification harness guide](docs/TRANSLATION_HARNESS.md).

## Correctness checks

- **Explicit cases** are a JSON array of objects with `stdin` (UTF-8 text) or `stdin_hex` (raw bytes). Pin expected stdout and stderr with the corresponding text or hex fields, and status with `exit_code`. Supply known results and edge cases to catch bugs in the C reference itself.
- **Seeded differential tests** sample one space-separated integer per `--int-range` and add a newline. Set ranges that match the C program's valid input domain. Include important boundary inputs as explicit cases because random sampling rarely hits them.
- **Comparison** checks stdout and stderr byte-for-byte and compares exit status. C crashes, timeouts, and detected undefined behavior invalidate the reference case. Rust compilation forbids unsafe code. Seeded cases run after repairs, and a mismatch reports the seed and failing input without publishing the candidate.

Start with deterministic standalone programs whose observable behavior is stdin, stdout, stderr, and exit status. Multi-file builds, command-line arguments, file side effects, and scheduler-dependent behavior are outside this first workflow. Passing the sampled cases gives evidence of equivalent behavior only for those inputs. UBSan catches some undefined behavior and does not establish that the C oracle is correct.

Safe Rust gives future translations ownership and lifetime checking, bounds-checked indexing, and type-checked sharing across threads. Types such as `Option` and `Result` can make missing values and failure handling explicit. Those are useful translation goals alongside data-race prevention. The standalone CLI measures behavioral agreement, not concurrent scheduling or performance. The separate pthreads workflow above handles concurrency-specific checks.

Run the local integration tests with the compilers on your PATH:

```sh
python3 -m unittest discover -v
```

The integration suite uses a local stub model server to exercise requests, repairs, and rejection of a candidate that fails seeded testing.

## xv6 x86

See the [xv6 guide](xv6/README.md) for the QEMU boot smoke test and Rust `memmove` translation checks.
