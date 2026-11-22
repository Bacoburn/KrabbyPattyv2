# xv6 x86 translation

- [`translation/`](translation/) contains the Rust implementations.
- [`kernel/`](kernel/) contains the C ABI adapters and xv6 integration patches.
- [`tests/`](tests/) contains the QEMU smoke test and host differential checker.
- [`tests/fixtures/`](tests/fixtures/) contains the C and Rust test drivers.

Run the commands below from the KrabbyPattyv2 repository root.

## Porting upstream files

Use the upstream filename stem for the Rust port. The integrated module for
`string.c` is [`kernel/string.rs`](kernel/string.rs), with a safe helper in
[`translation/string.rs`](translation/string.rs). An agent-generated candidate
for `fs.c` is saved as `translation/fs.rs` after host validation. The
`translation/` directory stages Rust sources for kernel integration. A staged
file becomes part of the bootable kernel once it is wired into the build and
passes the in-kernel checks.

Track one upstream file at a time. Within a file, give the model one function
or a small group of closely related functions plus the relevant declarations,
caller contracts, and invariants. Compare isolated behavior with upstream C,
then build the mixed kernel and run the focused checks and xv6 `usertests`.
A file is complete when every required symbol has a verified Rust replacement.

| Upstream file | Status |
| --- | --- |
| `string.c` | All eight routines run in the mixed kernel. |
| `fs.c` | Rust `skipelem` and `namecmp` run by default. The agent can generate and test the `dirlookup` scan in a trial kernel. |

## Boot smoke test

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
python3 -m xv6.tests.boot_smoke ../xv6-public
```

The two GCC flags keep legacy xv6 warnings from blocking the build on newer GCC
versions. The build uses the pinned upstream source as-is. If a check fails,
the script reports the stage and recent console output. Use `--timeout 60` if
software emulation needs more time on your machine.

## Check the Rust xv6 memmove helper

With the same xv6 checkout and `rustc` on your PATH, run:

```sh
python3 -m xv6.tests.memmove_check ../xv6-public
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
`--candidate path/to/string.rs` to check it with the same harness.

## Boot the mixed C/Rust kernel

Use a current stable Rust toolchain managed by rustup. Install the 32-bit
target, then build and test the mixed kernel:

```sh
rustup target add i586-unknown-linux-gnu
python3 -m xv6.tests.mixed_kernel ../xv6-public --usertests
```

The check exports the pinned C sources to a temporary directory and patches
that copy, so you can keep using the stock checkout as your reference. It
links a freestanding Rust archive into the existing xv6 kernel build. The archive
uses the target's x86 calling convention and requires no Linux runtime.

The mixed kernel links Rust implementations of all eight symbols from the
original kernel `string.c`: `memset`, `memcmp`, `memmove`, `memcpy`,
`strncmp`, `strncpy`, `safestrcpy`, and `strlen`. Their C callers use the
original ABI. In particular, xv6's `memcpy` permits overlap and its string
routines preserve xv6's padding and termination rules.

The kernel also calls the Ornith-generated [`translation/fs.rs`](translation/fs.rs)
from C pathname lookup. The [`kernel/fs.rs`](kernel/fs.rs) adapter converts
the C path to a byte slice, returns a pointer into the original path, and
copies back only the name bytes that xv6 would write. This preserves the
unused buffer tail, which C callers may leave uninitialized.
The same module includes the Ornith-generated `namecmp`. Its adapter accepts
both short C strings and fixed-width directory names.

At startup the kernel checks every ported symbol before reaching the shell.
The QEMU check requires the startup marker and an independent shell command
to pass. With `--usertests`, it also runs the original xv6 user-space
regression suite and requires `ALL TESTS PASSED` followed by the shell prompt.
Run without that flag for the quicker boot and kernel self-tests, or use
`--timeout` to increase the console deadline on slower machines.

## VS Code and Rust Analyzer

Open the KrabbyPattyv2 repository root in VS Code from WSL with `code .`.
Rust Analyzer discovers the root `Cargo.toml` and indexes the kernel
shim and Rust translation modules. If you pulled this update while VS Code
was open, run **Rust Analyzer: Restart Server** from the Command Palette.

`cargo check` checks the Rust sources. Use the mixed-kernel command above to
link the kernel and run its QEMU tests.

## Translate filesystem path parsing with Ollama

Start Ollama in WSL and use its installed `qwen2.5-coder:14b` model. From the
KrabbyPattyv2 root, generate an alternate candidate for `skipelem` from xv6's
`fs.c`:

```sh
python3 -m xv6.translation.agent ../xv6-public \
  --model qwen2.5-coder:14b --output fs-qwen.rs
```

The agent requests a fixed Rust function, compiles it in a freestanding-style
`no_std` crate with unsafe code forbidden, and compares its return offset and
all 14 bytes of the name buffer with upstream C. It can use compiler errors
and explicit mismatches to request repairs. The 1,000 seeded cases are held
back until the final check. A candidate is written only after it passes both
sets. The generated module is a host-verified candidate for later kernel
integration.

To use Qwen as the planner and Ornith as the translator on the same Ollama server:

```sh
python3 -m xv6.translation.agent ../xv6-public \
  --planner-model qwen2.5-coder:14b \
  --model 'hf.co/ornith-ai/Ornith-1.5-9B-GGUF:Q5_K_M' \
  --output fs-ornith-planned.rs --seed 42 --attempts 3 \
  --reasoning-effort none --max-tokens 2048
```

Qwen writes one brief from the upstream C and required Rust interface.
Ornith receives the same C and interface with the brief, and handles all
compiler and explicit-case repairs. The held-back checks stay the same.
`--reasoning-effort` and `--max-tokens` apply to the translator alone.
The default output path is `xv6/translation/fs.rs`. The integrated version
already occupies that path, so use `--output` to generate alternatives.
Omit `--planner-model` and choose a separate output path for a direct
comparison with the same seed and attempt budget.

To test the integrated Rust function against C without a model call:

```sh
python3 -m xv6.translation.agent ../xv6-public \
  --candidate xv6/translation/fs.rs --seed 2026 --count 3000
```

The agent uses the same `TRANSLATOR_ENDPOINT` and optional
`TRANSLATOR_API_KEY` settings as the standalone translator. The C function
and repair diagnostics are sent to the selected endpoint. Run the generated
code checks in an isolated environment.

### Test an alternate `namecmp`

From the repository root, keep the candidate in its own directory so it can
use the upstream filename stem without overwriting the integrated `fs.rs`:

```sh
mkdir -p xv6/candidates/namecmp
python3 -m xv6.translation.agent ../xv6-public \
  --function namecmp --planner-model qwen2.5-coder:14b \
  --model 'hf.co/ornith-ai/Ornith-1.5-9B-GGUF:Q5_K_M' \
  --output xv6/candidates/namecmp/fs.rs \
  --seed 42 --attempts 3 --reasoning-effort none --max-tokens 2048
```

The agent compares the exact signed result against upstream `namecmp` and
xv6's own `strncmp`. It covers early NULs, 14-byte names with no NUL,
high-bit bytes, and seeded inputs. To recheck an existing file, use
`--function namecmp --candidate xv6/candidates/namecmp/fs.rs` with the agent.

To test that candidate in the kernel:

```sh
python3 -m xv6.tests.mixed_kernel ../xv6-public \
  --namecmp-candidate xv6/candidates/namecmp/fs.rs --usertests
```

The trial uses the alternate `namecmp` in a temporary build so you can compare
it with the integrated version. QEMU checks the kernel self-tests and the
upstream `usertests` suite.

### Generate and boot-test `dirlookup` in one run

```sh
mkdir -p xv6/candidates/dirlookup
python3 -m xv6.translation.agent ../xv6-public \
  --function dirlookup --planner-model qwen2.5-coder:14b \
  --model 'hf.co/ornith-ai/Ornith-1.5-9B-GGUF:Q5_K_M' \
  --output xv6/candidates/dirlookup/fs.rs \
  --seed 42 --attempts 3 --reasoning-effort none --max-tokens 2048 \
  --kernel-check
```

The agent compares the scan against upstream C with simulated directory reads.
It checks empty slots, first matches, byte offsets, missing names, short
reads, and read counts. Once the host checks pass, `--kernel-check` builds a
temporary mixed kernel, runs the kernel self-tests and xv6 `usertests` in QEMU,
and saves the candidate only after both stages pass. It uses the same pinned
upstream checkout and Rust target as the mixed-kernel command.

The candidate implements the Rust directory scan. The C wrapper still manages
the locked inode, handles panic and the optional offset pointer, and acquires
the inode reference on a match. A trial build exercises those interfaces
through the real xv6 filesystem.
