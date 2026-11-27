use std::io::{self, BufRead, BufWriter, Write};

fn main() -> io::Result<()> {
    let mut stdout = BufWriter::new(io::stdout().lock());
    let mut rng = bitboard::Prng::seeded(12345);
    for line in io::stdin().lock().lines() {
        let line = line?;
        let mut fields = line.split_ascii_whitespace();
        let operation = fields.next().expect("missing operation");
        let square: u8 = fields.next().expect("missing square").parse().unwrap();
        let argument: u64 = fields.next().expect("missing argument").parse().unwrap();
        let actual = match operation {
            "knight" => bitboard::knight(square),
            "king" => bitboard::king(square),
            "rook" => bitboard::rook(square, argument),
            "bishop" => bitboard::bishop(square, argument),
            "queen" => bitboard::queen(square, argument),
            "piece" => bitboard::piece_key(u8::try_from(argument).unwrap(), square),
            "castle" => bitboard::castle_key(square),
            "ep" => bitboard::en_passant_key(square),
            "side" => bitboard::side_key(),
            "prng" => u64::from(rng.next_u32()),
            _ => panic!("unknown bitboard operation {operation}"),
        };
        writeln!(stdout, "{operation} {square} {argument} {actual}")?;
    }
    stdout.flush()
}
