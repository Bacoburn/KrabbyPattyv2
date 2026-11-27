use std::io::{self, BufRead};

fn count(board: &mut board::Board, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut total = 0;
    for mv in movegen::gen_legal_moves(board) {
        let undo = moves::do_move(board, mv);
        total += count(board, depth - 1);
        moves::undo_move(board, mv, undo);
    }
    total
}

fn main() -> io::Result<()> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        let mut fields = line.splitn(3, '\t');
        let name = fields.next().expect("missing case name");
        let depth = fields.next().expect("missing depth").parse().unwrap();
        let fen = fields.next().expect("missing FEN");
        let mut board = board::Board::from_fen(fen).expect("rejected reference FEN");
        let start = board.clone();
        let nodes = count(&mut board, depth);
        assert_eq!(board, start, "perft changed the position for {name}");
        println!("{name} depth {depth} {nodes}");
    }
    Ok(())
}
