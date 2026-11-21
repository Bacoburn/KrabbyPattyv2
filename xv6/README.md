# xv6 x86 translation

- [`translation/`](translation/) contains the Rust implementations.
- [`kernel/`](kernel/) contains the C ABI shim and xv6 integration patch.
- [`tests/`](tests/) contains the QEMU smoke test and host differential checker.
- [`tests/fixtures/`](tests/fixtures/) contains the C and Rust test drivers.

Run the commands below from the KrabbyPattyv2 repository root.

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
`--candidate path/to/memmove.rs` to check it with the same harness.

## Boot xv6 with Rust string routines

Use a current stable Rust toolchain managed by rustup. Install the 32-bit
target, then build and test the mixed kernel:

```sh
rustup target add i586-unknown-linux-gnu
python3 -m xv6.tests.mixed_kernel ../xv6-public --usertests
```

The check exports the pinned C sources to a temporary directory and patches
that copy, so you can keep using the stock checkout as your reference. It
links a freestanding Rust object into the existing xv6 kernel build. The Rust
object uses the target's x86 calling convention and has no Linux runtime
dependency.

The mixed kernel links Rust implementations of all eight symbols from the
original kernel `string.c`: `memset`, `memcmp`, `memmove`, `memcpy`,
`strncmp`, `strncpy`, `safestrcpy`, and `strlen`. Their C callers use the
original ABI. In particular, xv6's `memcpy` permits overlap and its string
routines preserve xv6's padding and termination rules.

At startup the kernel checks every ported symbol before reaching the shell.
The QEMU check requires the startup marker and an independent shell command
to pass. With `--usertests`, it also runs the original xv6 user-space
regression suite and requires `ALL TESTS PASSED` followed by the shell prompt.
Run without that flag for the quicker boot and string tests, or use
`--timeout` to increase the console deadline on slower machines.

## VS Code and Rust Analyzer

Open the KrabbyPattyv2 repository root in VS Code from WSL with `code .`.
Rust Analyzer discovers the root `Cargo.toml` and indexes the kernel
shim and Rust translation modules. If you pulled this update while VS Code
was open, run **Rust Analyzer: Restart Server** from the Command Palette.

`cargo check` checks the Rust sources. Use the mixed-kernel command above to
link the kernel and run its QEMU tests.
