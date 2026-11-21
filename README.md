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
python3 -m unittest discover -s tests -v
```

The integration suite uses a local stub model server to exercise requests, repairs, and rejection of a candidate that fails seeded testing.

## xv6 x86 boot smoke test

This check boots the original xv6 x86 kernel, waits for its shell, runs `echo`
with a unique marker, and checks for the marker on its own line followed by a
new shell prompt. It uses QEMU software emulation and temporary copies of the disk images,
so it works without KVM and leaves the disk images intact. Use the same check
later with images built from a mixed C/Rust kernel.

From this repository in an x86-64 Ubuntu or Debian WSL terminal:

```sh
sudo apt update
sudo apt install -y git python3 build-essential qemu-system-x86
git clone https://github.com/mit-pdos/xv6-public.git ../xv6-public
git -C ../xv6-public checkout --detach eeb7b415dbcb12cc362d0783e41c3d1f44066b17
make -C ../xv6-public -j2 \
  'CC=gcc -Wno-error=array-bounds -Wno-error=infinite-recursion' xv6.img fs.img
python3 xv6_smoke.py ../xv6-public
```

The two GCC flags keep legacy xv6 warnings from blocking the build on newer GCC
versions. The build uses the pinned upstream source as-is. If a check fails,
the script reports the stage and recent console output. Use `--timeout 60` if
software emulation needs more time on your machine.

## Check the Rust xv6 memmove helper

With the same xv6 checkout and `rustc` on your PATH, run:

```sh
python3 xv6_memmove_check.py ../xv6-public
```

This host-side check compiles the upstream `string.c` as its C reference.
It compares complete buffers and checks that both implementations return the
destination. It covers overlapping copies in both directions, disjoint copies,
identical ranges, zero-length copies, and 1,000 seeded cases by default.
Use `--seed` and `--count` to vary the run. A buffer mismatch includes the
input bytes and offsets needed to reproduce it.

The included Rust helper uses `core` slice behavior and supports overlapping
ranges within a single buffer. To try an Ollama-generated alternative, give the
model xv6's `memmove` function and ask for a Rust module exposing
`pub fn memmove(buf: &mut [u8], dst: usize, src: usize, len: usize) -> usize`.
Specify that both ranges are within the same buffer, overlap is allowed, and
the function returns `dst`. Save the source to a file and pass
`--candidate path/to/memmove.rs` to check it with the same harness.
