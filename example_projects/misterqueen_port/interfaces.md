# Mister Queen Rust module interfaces

Use Rust 2021 and the standard library. Square indices are `u8` with a1
equal to 0 and h8 equal to 63. A bitboard is `u64`. Use the C piece
encoding where zero is empty, pawn through king are 1 through 6, and black
has bit 0x10 set. Keep the C ordering for generated moves and stable tie
breaking in search. Use the same algorithm for standalone use and checks.

## bitboard

Expose `bit(square: u8) -> u64`,
`pop_lsb(mask: &mut u64) -> Option<u8>`, `king(square: u8) -> u64`,
`knight(square: u8) -> u64`, and `bishop`, `rook`, and `queen` with
signature `(square: u8, occupied: u64) -> u64`. It also exposes
`piece_key(piece: u8, square: u8) -> u64`, `side_key() -> u64`,
`castle_key(rights: u8) -> u64`, `en_passant_key(file: u8) -> u64`,
and `Prng::seeded(u32) -> Prng` with `next_u32(&mut self) -> u32`.
At module scope, use `include!("bitboard_data.rs");`. The workflow copies
the upstream literals into adjacent Rust arrays. It supplies
`MAGIC_BISHOP` and `MAGIC_ROOK` as `[u64; 64]`, and
`SHIFT_BISHOP` and `SHIFT_ROOK` as `[u32; 64]`. Use these arrays
directly when initializing and looking up attacks.
Move the C globals into owned tables. The computed state includes the
64-entry leaper and blocker-mask arrays, the 64-entry slider offsets,
the packed attack arrays, and the Zobrist keys. Build these by mutating
local values inside the initializer, then store the completed table
structs in an immutable `static OnceLock`. Lookups borrow fields from
`OnceLock::get_or_init`. Keep initializer helpers independent of the
public lookups so initialization cannot reenter the same lock.

Check rank and file before converting coordinates to a shift index.
Match the C attack outputs and Zobrist keys on all squares. Initialize
the hash keys from the C PRNG's fixed default state, independently of
any seeded PRNG later used for opening-book selection.

## board

Expose `Board` with the public fields in `board.h`. Use `[u8; 64]` for
squares, `u8` for color and castle, `i32` for material and position
scores, and `u64` for bitboards and hashes. Derive Clone, Debug, PartialEq,
and Eq. Expose `Board::startpos() -> Board`,
`Board::from_fen(fen: &str) -> Option<Board>`, and
`Board::set(&mut self, square: u8, piece: u8)`.

Expose the C piece and castling constants as `u8`, and
`material(piece: u8) -> i32` and
`position_value(piece: u8, square: u8) -> i32` for move ordering.
Use the exact piece-square values from C. Preserve both hashes,
including pawn and king contributions to the pawn hash and the castling
and en passant XORs. Support four- and six-field FEN, validating indices
before indexing. Treat the halfmove and fullmove fields as metadata,
as the C engine does.

## moves

Expose `Move { pub src: u8, pub dst: u8, pub promotion: u8 }` deriving
Clone, Copy, Debug, PartialEq, and Eq. Use a zero promotion or the
color-independent piece code. Implement `Move::from_uci(&str) -> Option<Move>`
and `Move::to_uci(self) -> String` for coordinate moves.

Expose `Undo`, `do_move(&mut Board, Move) -> Undo`,
`undo_move(&mut Board, Move, Undo)`, `do_null_move(&mut Board) -> Undo`,
`undo_null_move(&mut Board, Undo)`, and `score_move(&Board, Move) -> i32`.
Use Board::set to keep piece bitboards, scores, and hashes in sync.
Restore castling, en passant, and both hashes on undo. The SAN and PGN
utilities near the end of the C file are outside this module's interface.

## movegen

Expose `gen_moves(&Board) -> Vec<Move>`, `gen_legal_moves(&mut Board) -> Vec<Move>`,
`gen_attacks(&Board) -> Vec<Move>`, `is_check(&Board) -> bool`, and
`is_illegal(&Board) -> bool`. Preserve the distinction between pseudo-legal
and legal moves. Keep promotion variants, en passant, guarded castling,
and ordering as in C. For `is_illegal`, test whether the side to move
can capture the other king, which is the check used after `do_move`.
After legal move generation the input board must be restored.

## evaluation

Expose `evaluate(&Board) -> i32` and `evaluate_pawns(&Board) -> i32`.
Use the upstream material, positional, and stacked-pawn scoring from
the side-to-move perspective.

## tables

Expose `Table` and `PawnTable`, owning their allocated entries. Implement

- `Table::new(bits: u8) -> Table`
- `Table::get_move(&self, key: u64) -> Option<Move>`
- `Table::set_move(&mut self, key: u64, depth: i32, mv: Move)`
- `Table::set(&mut self, key: u64, depth: i32, value: i32, flag: u8)`
- `Table::get(&self, key: u64, depth: i32, alpha: i32, beta: i32) -> Option<i32>`
- `PawnTable::new(bits: u8) -> PawnTable`
- `PawnTable::get(&self, key: u64) -> Option<i32>`
- `PawnTable::set(&mut self, key: u64, value: i32)`

Expose `TABLE_NONE`, `TABLE_EXACT`, `TABLE_ALPHA`, and `TABLE_BETA` as `u8`.
Preserve the hash index, depth replacement and bound rules.

## opening_book

Expose `book_move(board: &mut Board, rng: &mut bitboard::Prng) -> Option<Move>`.
The workflow extracts every C table entry to `book.tsv` adjacent to the
module. Each line contains four tab-separated decimal fields for the
hash as u64, source square as u8, destination as u8, and weight as u32.
Use `include_str!("book.tsv")`, preserve row order within each hash, and
pick a legal move with the C weighting. Return None when there is no book
entry or the weighted choice does not match a legal move.

## search

Expose `SearchOptions { pub use_book: bool, pub duration: Option<std::time::Duration> }`
and `search(board: Board, options: SearchOptions, cancelled: &std::sync::atomic::AtomicBool,
report: impl FnMut(&str)) -> Option<Move>`. The callback takes complete
UCI `info` lines without trailing newlines. The caller handles printing
`bestmove`. Preserve iterative deepening, aspiration windows, move
ordering, alpha-beta, the transposition and pawn tables, null-move
pruning, and quiescence search. Check cancellation and the deadline inside
the search, and use the best completed iteration when interrupted.

## uci

Expose `pub fn run() -> std::io::Result<()>`. Read stdin and emit UCI replies
on stdout. Handle `uci`, `isready`, `position startpos [moves ...]`,
`position fen`, `go`, `go infinite`, `go movetime`, `go ponder`,
`stop`, `quit`, and EOF as in the C engine. Identify the engine as
`Mister Queen` and the author as `Michael Fogleman`. Keep the command
loop responsive while search runs on an owned board snapshot. Signal
the search with an AtomicBool and join it before replacing a live worker,
and on exit. Flush complete protocol lines. Stop and position changes
must be safe when no search is active. The standalone PGN book builder
and the `perft`, `bk`, and `test N` diagnostic commands are outside
the initial UCI port. Move-count checks use a separate Rust harness.
