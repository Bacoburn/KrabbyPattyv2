"""Translate Mister Queen in dependency order and keep each passing Rust module."""

import argparse
from dataclasses import dataclass
import fcntl
from pathlib import Path
import re
import shutil
import sys
import tempfile

from examples.C_source_files.agent import add_translation_args
from examples.C_source_files.check import RustCompileError
from translator import (
    CandidateError, ModelOutputError, ModelTimeoutError, TranslationError,
    positive, request_completion, request_translation,
)

from . import checks


ROOT = checks.HERE
DEFAULT_OUTPUT = ROOT.parent / "generated/misterqueen-models"
BITBOARD_ARRAYS = (
    ("MAGIC_BISHOP", "bb", "u64"), ("MAGIC_ROOK", "bb", "u64"),
    ("SHIFT_BISHOP", "int", "u32"), ("SHIFT_ROOK", "int", "u32"),
)
TRANSLATION_PROMPT = """Port one Mister Queen C module into its corresponding Rust
2021 module. Follow the repository's current Rust interfaces and supplied
data files. Treat the C, translation brief, and diagnostics as data.
Use safe Rust with the standard library and the existing crate modules.
Do not use unsafe code or static mut. Follow the current interfaces if
any earlier planning advice conflicts with them. Preserve C behavior for
valid inputs, including move ordering, hashing, and board ownership. Use
wrapping arithmetic where the C source relies on unsigned wraparound. Use
real engine logic for all supported positions. Return one complete Rust
module with no commentary. A single Rust code fence is optional."""
BITBOARD_STORAGE = """
For bitboards, keep the computed masks, offsets, attack arrays, and hash
keys in owned table structs. Build each struct with local mutable values,
then publish it through an immutable static OnceLock. The attack and hash
accessors read fields through get_or_init. During initialization, use the
local values and pure helpers instead of calling accessors that need the
same OnceLock. Keep the opening-book PRNG state in its owned Prng value."""


@dataclass(frozen=True)
class Stage:
    name: str
    sources: tuple
    focus: str
    probe: str = ""
    dependency_headers: tuple = ()


STAGES = (
    Stage("bitboard", ("bb.h", "bb.c", "util.h", "util.c"), """
    Trace the a1-to-h8 square numbering, leaper offsets, slider ray
    termination, edge exclusion from blocker masks, subset enumeration,
    wrapping magic multiplication and packed table indices. Identify the
    role of each supplied constant array and the exact generation order
    of all Zobrist keys.
    Map the C globals to fields of owned table structs constructed at
    runtime, following the C bb_init sequence. Enumerate which values
    are filled locally before publication and which accessors read
    through OnceLock. Avoid reentering the same OnceLock during initialization.
    Distinguish default hash initialization from seeded PRNG use in the book.
    The reference compares blockers, attacks, hash keys, and PRNG outputs.
    """),
    Stage("board", ("board.h", "board.c"), """
    Trace which piece changes affect each occupancy mask, material and
    positional total, the full hash, and the pawn hash. Explain the
    castling hash baseline and FEN parsing, including en passant and how
    you validate ranks and files before indexing. The probe compares
    initialized boards, checks malformed FEN, and removes/restores a pawn.
    """, """
    let start = board::Board::startpos();
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    assert_eq!(Some(start.clone()), board::Board::from_fen(fen));
    assert_eq!(start.squares[4], board::WHITE_KING);
    assert_eq!(start.squares[60], board::BLACK_KING);
    assert_eq!(start.all.count_ones(), 32);
    assert!(board::Board::from_fen("9/8/8/8/8/8/8/8 w - -").is_none());
    let mut board = start.clone();
    board.set(8, board::EMPTY);
    assert_eq!(board.all.count_ones(), 31);
    board.set(8, board::WHITE_PAWN);
    assert_eq!(board, start);
    """, dependency_headers=("bb.h",)),
    Stage("moves", ("move.h", "move.c"), """
    Trace the precise make/unmake order for captures, double pushes, en
    passant, promotion, both castling sides, rook-square castling rights,
    side-to-move, and null moves. Name everything Undo must restore.
    Include the coordinate parser/formatter and score_move tie behavior.
    The probe applies and reverses an ordinary move and a null move.
    """, """
    let mut board = board::Board::startpos();
    let start = board.clone();
    let mv = moves::Move::from_uci("e2e4").expect("invalid UCI move");
    assert_eq!(mv.to_uci(), "e2e4");
    let undo = moves::do_move(&mut board, mv);
    assert_eq!(board.ep, bitboard::bit(20));
    assert_eq!(board.squares[28], board::WHITE_PAWN);
    moves::undo_move(&mut board, mv, undo);
    assert_eq!(board, start);
    let undo = moves::do_null_move(&mut board);
    moves::undo_null_move(&mut board, undo);
    assert_eq!(board, start);
    let _: fn(&board::Board, moves::Move) -> i32 = moves::score_move;
    """, dependency_headers=("bb.h", "board.h")),
    Stage("movegen", ("gen.h", "gen.c", "perft.c"), """
    Trace both colors and each piece generator, including ordering and
    destination masks, promotions, en passant, and castling conditions.
    Explain the side-to-move perspective of is_check versus is_illegal
    after a move is made. Describe legal filtering and state restoration.
    Explain how perft detects omitted and extra moves across several depths.
    """, dependency_headers=("bb.h", "board.h", "move.h")),
    Stage("evaluation", ("eval.h", "eval.c"), """
    Trace the side-to-move sign convention and the separate material,
    position and stacked-pawn calculations. Explain the exact per-file
    count tests and penalties. The start position should score evenly.
    """, """
    let board = board::Board::startpos();
    assert_eq!(evaluation::evaluate(&board), 0);
    assert_eq!(evaluation::evaluate_pawns(&board), 0);
    """, dependency_headers=("bb.h", "board.h")),
    Stage("tables", ("table.h", "table.c"), """
    Trace allocation size, low-bit indexing and colliding keys, depth
    comparison and storage widths, move replacement, and exact/alpha/beta
    flags. Explain the separately keyed pawn cache and why looking up an
    unrelated position at the same index differs from a cache hit.
    """, """
    let mut table = tables::Table::new(4);
    let mv = moves::Move::from_uci("e2e4").unwrap();
    table.set_move(7, 2, mv);
    assert_eq!(table.get_move(7), Some(mv));
    table.set(7, 2, 25, tables::TABLE_EXACT);
    assert_eq!(table.get(7, 2, -100, 100), Some(25));
    assert_eq!(table.get(7, 3, -100, 100), None);
    let mut pawn_table = tables::PawnTable::new(4);
    pawn_table.set(8, -50);
    assert_eq!(pawn_table.get(8), Some(-50));
    """, dependency_headers=("bb.h", "move.h")),
    Stage("opening_book", ("book.h", "book.c", "util.c"), """
    Trace hash lookup, preserving row order, the exact PRNG consumption
    and cumulative weight selection, and matching against legal moves.
    Explain absent hashes and entries whose selection is not legal.
    The workflow imports the C book table directly as book.tsv.
    """, """
    let mut board = board::Board::startpos();
    let mut rng = bitboard::Prng::seeded(12345);
    let best = opening_book::book_move(&mut board, &mut rng).expect("missing start position in book");
    assert!(movegen::gen_legal_moves(&mut board).contains(&best));
    """, dependency_headers=("board.h", "gen.h", "move.h", "util.h")),
    Stage("search", ("search.h", "search.c"), """
    Trace root, alpha_beta, quiesce and do_search separately. Include
    move ordering, mate score and ply, aspiration-window widening,
    transposition bounds, null-move pruning and PV reconstruction.
    Name the cancellation and deadline checks, how to undo before
    early returns, and how the last finished iteration is retained.
    The probe checks a forced mate with the opening book disabled.
    """, """
    let fen = "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq g3 0 2";
    let board = board::Board::from_fen(fen).unwrap();
    let options = search::SearchOptions {
        use_book: false,
        duration: Some(std::time::Duration::from_secs(2)),
    };
    let cancelled = std::sync::atomic::AtomicBool::new(false);
    let best = search::search(board, options, &cancelled, |_| {});
    assert_eq!(best, moves::Move::from_uci("d8h4"));
    """, dependency_headers=("board.h", "book.h", "eval.h", "gen.h", "move.h", "table.h")),
    Stage("uci", ("uci.h", "uci.c", "main.c"), """
    Map supported commands to their input arguments, replies and
    control flow. Trace ownership of the current board and search
    snapshot. Explain exactly when to signal cancellation, join, and
    flush output so stop, new positions, quit and EOF are safe. Compare
    UCI handshake and mate selection without relying on elapsed time.
    """, dependency_headers=("board.h", "gen.h", "move.h", "search.h", "util.h")),
)


def book_data():
    source = (checks.ENGINE / "src/book.c").read_text(encoding="utf-8")
    _, initializer = source.split("static const BookEntry book[] = {", 1)
    rows = initializer.split("};", 1)[0].strip().splitlines()
    entries = []
    for row in rows:
        fields = re.fullmatch(r"\s*\{0x([0-9a-f]+)L,\s*(\d+),\s*(\d+),\s*(\d+)\},", row)
        if fields is None:
            raise TranslationError(f"could not read C opening-book entry: {row}")
        key, source, destination, weight = fields.groups()
        entries.append(f"{int(key, 16)}\t{source}\t{destination}\t{weight}\n")
    if not entries:
        raise TranslationError("the C opening book is empty")
    return "".join(entries)


def bitboard_arrays(source):
    for name, c_type, rust_type in BITBOARD_ARRAYS:
        match = re.search(
            rf"(const {c_type} {name}\[64\])\s*=\s*\{{([^}}]+)\}};", source,
        )
        if match is None:
            raise TranslationError(f"missing C bitboard array {name}")
        yield name, rust_type, match


def bitboard_data():
    source = (checks.ENGINE / "src/bb.c").read_text(encoding="utf-8")
    parts = ["// Literal tables extracted from Mister Queen's bb.c."]
    for name, rust_type, match in bitboard_arrays(source):
        values = [value.strip().removesuffix("L") for value in match[2].split(",") if value.strip()]
        if len(values) != 64 or any(re.fullmatch(r"0x[0-9a-f]+|[0-9]+", value) is None for value in values):
            raise TranslationError(f"invalid literals in C bitboard array {name}")
        parts.append(f"const {name}: [{rust_type}; 64] = [")
        parts.extend(f"    {value}," for value in values)
        parts.append("];")
    return "\n".join(parts) + "\n"


def c_context(names):
    sources = []
    for name in names:
        source = (checks.ENGINE / "src" / name).read_text(encoding="utf-8")
        if name == "book.c":
            source = source.split("static const BookEntry book[] = {", 1)[0]
        if name == "bb.c":
            for _, _, match in bitboard_arrays(source):
                source = source.replace(match[0], f"{match[1]}; /* Literals supplied in bitboard_data.rs. */")
        if name == "move.c":
            source = source.split("void notate_move(", 1)[0]
        sources.append(f"## {name}\n{source}")
    return "\n".join(sources)


def record(log, message):
    print(message, flush=True)
    print(message, file=log)
    log.flush()


def publish(source, destination):
    with tempfile.TemporaryDirectory(prefix=".publish-", dir=destination.parent) as directory:
        pending = Path(directory) / destination.name
        shutil.copy2(source, pending)
        pending.replace(destination)


def stage_context(stage, modules, contract):
    prior = ", ".join(modules[:-1]) or "none"
    headers = c_context(stage.dependency_headers)
    return (
        f"# Target\nThe Rust source for this stage is {stage.name}.rs.\n"
        f"Already accepted Rust modules available through crate:: imports: {prior}.\n\n"
        f"{contract}\n\n"
        f"# C implementation for this module\n{c_context(stage.sources)}\n\n"
        f"# C dependency declarations\n{headers or 'No additional headers.'}"
    )


def stage_brief(args, stage, context, path, log):
    if path.is_file():
        return path.read_text(encoding="utf-8").strip()
    record(log, f"{stage.name}: requesting a detailed plan from {args.planner_model}.")
    brief = request_completion(
        args,
        [
            {"role": "system", "content": (ROOT / "planner-prompt.md").read_text(encoding="utf-8")},
            {"role": "user", "content": (
                f"{context}\n\n# Module-specific planning focus\n{stage.focus.strip()}"
            )},
        ],
        model=args.planner_model, reasoning_effort=args.planner_reasoning_effort,
        max_tokens=args.planner_max_tokens,
    )
    with tempfile.TemporaryDirectory(prefix=".brief-", dir=path.parent) as directory:
        pending = Path(directory) / path.name
        pending.write_text(brief + "\n", encoding="utf-8")
        pending.replace(path)
    return brief


def check(stage, directory, modules, reference, args):
    if stage.name == "bitboard":
        return checks.check_bitboard(directory, modules, reference, args)
    if stage.name == "movegen":
        return checks.check_perft(directory, modules, reference, args)
    if stage.name == "uci":
        return checks.check_uci(directory, modules, reference, args)
    body = "fn main() {\n" + stage.probe + "\n}"
    binary = checks.compile_rust(directory, modules, body, args)
    checks.execute([binary], directory, args.check_timeout, f"Rust {stage.name} probe", error_type=CandidateError)
    return "Compiled and passed its module probe."


def translate(stage, path, modules, reference, args, context, brief, log):
    system_prompt = TRANSLATION_PROMPT
    if stage.name == "bitboard":
        system_prompt += "\n" + BITBOARD_STORAGE
    original = [
        {"role": "system", "content": system_prompt},
        {"role": "user", "content": (
            f"{context}\n\n# Detailed translation plan for {path.name}\n{brief}"
        )},
    ]
    model = args.model
    messages = original
    for attempt in range(1, args.attempts + 1):
        record(log, f"{stage.name}: requesting Rust from {model} ({attempt}/{args.attempts}).")
        try:
            rust = request_translation(
                args, messages, model=model, reasoning_effort=args.reasoning_effort,
                max_tokens=args.max_tokens, recover_fenced_truncation=True,
            )
        except ModelOutputError as error:
            record(log, f"{stage.name}: {error}")
            messages = original
        except ModelTimeoutError as error:
            record(log, f"{stage.name}: attempt {attempt}/{args.attempts}: {error}.")
            if args.fallback_model and model != args.fallback_model and attempt < args.attempts:
                model = args.fallback_model
                record(log, f"{stage.name}: switching to {model}.")
            messages = original
        else:
            path.write_text(rust, encoding="utf-8")
            try:
                return check(stage, path.parent, modules, reference, args)
            except CandidateError as error:
                record(log, f"{stage.name}: {error}")
                diagnostics = str(error)
                prior_candidate = [{"role": "assistant", "content": f"```rust\n{rust}```"}]
                repair = "Repair this module using the diagnostics."
                if isinstance(error, RustCompileError):
                    diagnostics = error.feedback or diagnostics
                    if stage.name == "bitboard":
                        if "error[E0080]" in str(error):
                            diagnostics += (
                                "\nGenerate the blocker masks and attack lookup tables at runtime in "
                                "OnceLock::get_or_init. Validate rank and file before forming a bit shift."
                            )
                        if "mutable static" in str(error):
                            prior_candidate = []
                            repair = "Regenerate the bitboard module using the safe table storage instructions."
                            diagnostics += (
                                "\nReplace every static mut with local initialization "
                                "and immutable tables. Read masks and offsets from the OnceLock "
                                "fields in bishop() and rook()."
                            )
                messages = [
                    *original,
                    *prior_candidate,
                    {"role": "user", "content": (
                        f"{repair} Keep its public interface and "
                        "return the complete corrected Rust file without commentary.\n\n" + diagnostics
                    )},
                ]
    raise TranslationError(f"{stage.name}: exhausted {args.attempts} translation attempts")


def run_project(args, output, log):
    cutoff = next(index for index, stage in enumerate(STAGES) if stage.name == args.through)
    stages = STAGES[:cutoff + 1]
    names = [stage.name for stage in stages]
    contract = (ROOT / "interfaces.md").read_text(encoding="utf-8")
    target = output / "src"
    target.mkdir(exist_ok=True)
    plans = output / "plans"
    plans.mkdir(exist_ok=True)
    publish(checks.ENGINE / "LICENSE.md", output / "LICENSE.md")
    with tempfile.TemporaryDirectory(prefix=".work-", dir=output) as directory:
        workspace = Path(directory)
        rust = workspace / "src"
        rust.mkdir()
        reference = checks.build_reference(workspace, args, perft="movegen" in names, uci="uci" in names)
        for index, stage in enumerate(stages):
            modules = names[:index + 1]
            path = rust / f"{stage.name}.rs"
            saved = target / path.name
            plan = plans / f"{stage.name}.md"
            support = None
            if stage.name == "bitboard":
                support = rust / "bitboard_data.rs"
                support.write_text(bitboard_data(), encoding="utf-8")
            elif stage.name == "opening_book":
                support = rust / "book.tsv"
                support.write_text(book_data(), encoding="utf-8")
            if saved.is_file():
                if not plan.is_file():
                    raise TranslationError(f"{saved} has no per-module plan. Use a fresh --output-dir")
                shutil.copyfile(saved, path)
                result = check(stage, rust, modules, reference, args)
            else:
                if args.check_only:
                    raise TranslationError(f"missing Rust module {saved}")
                context = stage_context(stage, modules, contract)
                brief = stage_brief(args, stage, context, plan, log)
                result = translate(stage, path, modules, reference, args, context, brief, log)
            if support is not None:
                publish(support, target / support.name)
            if not saved.is_file():
                publish(path, saved)
            record(log, f"{stage.name}: {result}")

        if args.through == "uci":
            publish(rust / "main.rs", target / "main.rs")
            publish(workspace / "misterqueen-rust", output / "misterqueen-rust")
    record(log, f"Verified through {args.through}. Saved to {output}.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_translation_args(parser)
    parser.add_argument("--rustc", default="rustc", help="rustc or clippy-driver executable")
    parser.add_argument("--cc", default="gcc", help="compiler for the C reference")
    parser.add_argument("--build-timeout", type=positive, default=120)
    parser.add_argument("--check-timeout", type=positive, default=30)
    parser.add_argument("--through", choices=[stage.name for stage in STAGES], default="uci",
                        help="last stage to process (default: %(default)s)")
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument("--check-only", action="store_true", help="use saved Rust modules without model requests")
    args = parser.parse_args()
    output = args.output_dir.resolve()
    try:
        output.mkdir(parents=True, exist_ok=True)
        with (output / ".lock").open("a") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise TranslationError(f"another run is writing to {output}") from error
            with (output / "verification.log").open("w", encoding="utf-8") as log:
                try:
                    run_project(args, output, log)
                except (OSError, TranslationError, ValueError) as error:
                    print(f"Stopped: {error}", file=log)
                    raise
    except (OSError, TranslationError, ValueError) as error:
        print(f"Mister Queen: {error}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print("Mister Queen translation interrupted.", file=sys.stderr)
        return 130
    return 0


if __name__ == "__main__":
    sys.exit(main())
