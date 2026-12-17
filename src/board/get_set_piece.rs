use crate::{Board, Piece, Square};

impl Board {
  /// Set a [square](Square) on the board to a particular [piece](Piece).
  #[inline]
  pub fn set_piece(&mut self, kind: Piece, square: Square) {
    let position: usize = square as usize;
    let mask: u64 = 1u64 << position;

    self.pieces[kind as usize] |= mask;
    self.board[position] = Some(kind);
  }

  /// Get a [piece](Piece) from the board at a given [square](Square).
  #[inline(always)]
  pub fn get_piece(&self, square: Square) -> Option<Piece> {
    self.board[square as usize]
  }
}

#[cfg(test)]
mod tests {
  use crate::{Board, Piece, Square::*};

  #[test]
  fn test_board_get_set() {
    let mut board = Board::new();
    board.set_piece(Piece::WhitePawn, A6);
    assert_eq!(board.get_piece(A6), Some(Piece::WhitePawn))
  }
}
