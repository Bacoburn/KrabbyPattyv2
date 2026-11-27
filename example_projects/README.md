# Project translation targets

[Mister Queen](misterqueen/) is a C99 chess engine by Michael Fogleman. This
directory contains the upstream snapshot at commit `24c402a8cb31c1dfa432c54d60a3b541f1472096`
with its [MIT license](misterqueen/LICENSE.md) and the bundled TinyCThread
license notices. The engine has 3,110 lines of C excluding the embedded
opening book and TinyCThread, plus headers. It uses bitboards, Zobrist
hashing, a transposition table, iterative deepening, quiescence search, and
the Universal Chess Interface (UCI). It builds on Linux with GCC, GNU Make,
and pthreads. [Upstream revision](https://github.com/fogleman/MisterQueen/tree/24c402a8cb31c1dfa432c54d60a3b541f1472096)

## Build and check the C reference

From the KrabbyPattyv2 root, build the engine and check its UCI handshake.

```bash
make -C example_projects/misterqueen USE_VERSION=false
printf 'uci\nisready\nquit\n' | example_projects/misterqueen/main
```

The engine prints its name and author, followed by `uciok` and `readyok`.
For an interactive search check, run `example_projects/misterqueen/main`
and enter the following commands.

```text
position fen rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq g3 0 2
go infinite
```

Wait for `bestmove d8h4`, then enter `quit`. This position has a forced
mate in one and the command disables opening-book selection.

Compile the move-generation baseline against the engine objects.

```bash
engine=example_projects/misterqueen
gcc -std=c99 -Wall -Wextra -Werror -I "$engine/src" \
    example_projects/misterqueen_perft.c \
    "$engine"/build/release/{bb,board,gen,move,perft,util}.o \
    -o "$engine/bin/release/perft-baseline"
"$engine/bin/release/perft-baseline"
```

```text
start depth 4 197281
kiwipete depth 3 97862
endgame depth 4 43238
promotion depth 4 422333
```

For a Rust port, compare the legal move counts at the same positions and
depths, then run the same UCI handshake and forced-mate check. Timed search
output can vary with scheduling, and opening-book choices can vary with the
random seed. The upstream engine does not detect draws by repetition.
The existing `translate.sh` workflow accepts standalone examples, so a
full port needs a multi-file translation workflow.
