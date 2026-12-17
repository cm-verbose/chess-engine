use chess_engine::{self, Board, Piece::*, Square::*};

fn main() {
  let mut board = Board::new();
  board.set_piece(BlackKing, A6);
  println!("{}", board)
}
