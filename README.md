# KrabbyPattyv2

## About

KrabbyPattyv2 is a closed-loop translator from standalone C11 command-line programs to safe Rust 2021. A local model drafts the Rust; the build gate rejects unsafe code; differential tests compare stdout, stderr, and exit status byte for byte against the C reference; and each mismatch is returned to the model as a concrete failing input for a bounded repair attempt. Hardening targets add a Kani proof over the translated function. For new C examples, the pipeline can draft the contract and proof harness before translation.

## Translating C projects

A multi-file C project needs a runner that can integrate Rust with the existing
code, build the project, and run its tests. The runner can translate selected
routines in stages and save each passing build as a checkpoint. For a single
self-contained C file, see the [standalone translation workflow](#run-the-standalone-translator-with-your-own-cases).

### Runnable xv6 example

The repository includes a bootable mixed C/Rust xv6 kernel so you can try the
result of a project-level translation. It includes **188 verified Rust
translation checkpoints** covering the default xv6 x86 kernel's C routines.
The final `sys_exit` checkpoint passed the upstream xv6 `usertests` suite in
QEMU. The image uses the original xv6 bootloader and assembly, the kernel's C
adapters, and the bundled C user programs. [Final verification log](example_projects/xv6_OS/generated/sys_exit/verification.log)

From the repository root, run:

```sh
./example_projects/xv6_OS/boot-xv6.sh
```

Pass a QEMU executable or wrapper as the first argument when it is installed
outside `PATH`. If the disk images are missing, the launcher rebuilds and tests
them from the saved checkpoints. That first build needs Python, Make, GCC and
binutils with 32-bit x86 support, Perl, `patch`, and Rust with the
`i586-unknown-linux-gnu` target. Booting and rebuilding from the saved checkpoints
work without Ollama.

At the xv6 `$` prompt, try `ls` or `echo hello`. Press **Ctrl+A**, then **X**, to
exit QEMU. Guest writes are temporary, so the saved images stay reusable.

The xv6 project lives under `example_projects/xv6_OS/`:

| Path | Contents |
| --- | --- |
| `original_xv6_86/` | Vendored MIT xv6 x86 source tree |
| `xv6_translation/` | Translation runner, C integration patches, and QEMU checks |
| `generated/` | Accepted Rust sources, translation plans, and verification logs |
| `translate-xv6.sh` | Generate stages, recheck checkpoints, or restore disk images |
| `boot-xv6.sh` | Launch the final checkpoint in QEMU |

The launcher stores local images in `example_projects/xv6_OS/generated/sys_exit/`.
For the Qwen4 workflow and full verification commands, see the [xv6 translation guide](example_projects/xv6_OS/xv6_translation/README.md).

## Run a hardening example

The standalone hardening workflow uses one model pass for the translation brief
and another for Rust generation. Candidates proceed through Clippy with unsafe
code forbidden and must pass the example's Kani proof harness. For new C examples,
the runner can draft the contract and harness before translation. [C hardening examples](examples/C_source_files/README.md)

With Ollama, Rust, Clippy, and Kani installed, translate the atomic worker example:

```sh
./translate.sh --kani atomic_work_index
```

The translation, brief, and Kani report are saved under `examples/C_source_files/generated-kani/atomic_work_index/`. Rerun the same command to continue failed or incomplete work. The runner skips verified candidates.

The [memory ownership and lifetimes corpus](examples/mem_ownership_lifetimes/README.md)
contains 40 C examples of use-after-free, double-free, dangling stack pointers,
and uninitialized reads. Run `./translate.sh --corpus mem_ownership_lifetimes`
to translate and check all 40.

The [buffers, pointers, and strings corpus](examples/buf_ptr_str/README.md)
covers four more classes of C bugs with 40 examples. Run
`./translate.sh --corpus buf_ptr_str` to translate and check the batch.

The [arithmetic and error handling corpus](examples/arith_and_err/README.md)
includes 40 examples covering signed overflow, invalid division, implicit
conversions, and ignored errors. Run `./translate.sh --corpus arith_and_err`
to translate and check the batch.

## Translate multithreaded examples

The [pthreads corpus](examples/multi_thread/README.md) includes 15 examples
with Loom and Shuttle harnesses. Use `./translate-multi.sh atomic_counter`
to translate one with Loom, or add `--checker both` to run both checkers.

## OpenTTD save-container experiment

The OpenTTD target investigates binary-to-Rust reconstruction for a bounded
save-container and chunk-directory scanner. The target includes a stripped
reference binary build, a Rust control implementation, differential fixtures,
and a Kani harness. [OpenTTD target guide](targets/openttd_save/README.md)

## Run the standalone translator with your own cases

Use Linux with Python 3.10+, a C compiler with UBSan support such as GCC, and a recent stable Rust compiler. No Python packages are required.

Start an OpenAI-compatible chat-completions server. Set `TRANSLATOR_ENDPOINT`
to its API base if it differs from `http://127.0.0.1:11434/v1`. If the provider
requires authentication, set `TRANSLATOR_API_KEY` in your shell. Pass the exact
model ID advertised by the server.

```sh
python3 translator.py input.c \
  --model '<exact-model-id>' \
  --cases input-cases.json --output input.rs \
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

Run the standalone translator tests with the C and Rust compilers on `PATH`:

```sh
python3 -m unittest -v tests.test_translator
```

The tests use a local stub model server to exercise requests, candidate repairs,
and rejection of candidates that fail seeded testing.
