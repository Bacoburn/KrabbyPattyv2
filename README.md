# KrabbyPattyv2

An AI-assisted translator for standalone C11 command-line programs that read stdin. The agent generates one Rust 2021 source file using the standard library, then uses compiler diagnostics and explicit-case failures to repair it. A successful candidate must also pass any requested seeded differential tests before the CLI writes the Rust source.

## Run a translation

Use Linux with Python 3.10+, a C compiler with UBSan support such as GCC, and a recent stable Rust compiler. No Python packages are required.

Start an OpenAI-compatible chat-completions server with the model you want to use. Set `TRANSLATOR_ENDPOINT` to its API base, including `/v1` if required. It defaults to `http://127.0.0.1:11434/v1`. If the provider requires authentication, set `TRANSLATOR_API_KEY` securely in your shell. Use the model ID advertised by your server for the model you called `orithn9B`.

```sh
python3 translator.py examples/sum.c \
  --model '<exact-model-id>' \
  --cases examples/sum-cases.json --output sum.rs \
  --fuzz-count 100 --seed 42 \
  --int-range -2147483648 2147483647 \
  --int-range -2147483648 2147483647
```

The CLI sends your C source and any repair diagnostics, which can include test inputs and outputs, to the configured model server. It compiles and executes the C and generated Rust as local processes. Run it with trusted inputs in an isolated environment appropriate for executing generated code.

## Correctness checks

- **Explicit cases** are a JSON array of objects with a UTF-8 `stdin` string and optional `stdout`, `stderr`, and `exit_code` expectations. Supply known results and edge cases to catch bugs in the C reference itself.
- **Seeded differential tests** sample one space-separated integer per `--int-range` and add a newline. Set ranges that match the C program's valid input domain. Include important boundary inputs as explicit cases because random sampling rarely hits them.
- **Comparison** checks stdout and stderr byte-for-byte and compares exit status. C crashes, timeouts, and detected undefined behavior invalidate the reference case. Rust compilation forbids unsafe code. Seeded cases run after repairs, and a mismatch reports the seed and failing input without publishing the candidate.

Start with deterministic standalone programs whose observable behavior is stdin, stdout, stderr, and exit status. Multi-file builds, command-line arguments, file side effects, and scheduler-dependent behavior are outside this first workflow. Passing the sampled cases gives evidence of equivalent behavior only for those inputs. UBSan catches some undefined behavior and does not establish that the C oracle is correct.

Safe Rust gives future translations ownership and lifetime checking, bounds-checked indexing, and type-checked sharing across threads. Types such as `Option` and `Result` can make missing values and failure handling explicit. Those are useful translation goals alongside data-race prevention. This version measures behavioral correctness. Concurrency-specific validation and performance benchmarks are future work.

Run the local integration tests with the compilers on your PATH:

```sh
python3 -m unittest discover -v
```

The integration suite uses a local stub model server to exercise requests, repairs, and rejection of a candidate that fails seeded testing.

## C-to-Rust bug-fix examples

The [bug-fix examples](examples/bugfixes/) contain standalone C programs and
expected results. With Ollama running, use the shortcut for an Ornith brief
and a Qwen 3.8 translation:

```sh
./bugfix.sh batch_index overlap_copy
```

Use `./bugfix.sh --hardening` for the ten
[working C programs](examples/bugfixes/hardening/) that exercise bounds,
ownership, and synchronization during translation.

## xv6 x86

See the [xv6 guide](xv6/README.md) for the QEMU boot smoke test and Rust `memmove` translation checks.
