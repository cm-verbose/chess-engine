use crate::Piece;
use std::fmt::{self, Display, Formatter, Write};
use strum::EnumCount;

/// A "*row*" on the chess board.
const BOARD_RANKS: usize = 8;
/// A "*column*" on the chess board.
const BOARD_FILES: usize = 8;

/// The total number of squares on a board.
const BOARD_SQUARES: usize = BOARD_FILES * BOARD_RANKS;

/// Representation of a chess board.
pub struct Board {
  /// The different pieces as overlayed layers where each [`u64`] value
  /// represents a layer's different pieces.
  pub(super) pieces: [u64; Piece::COUNT],

  /// The visual representation of a board. Contains an [`Option<Piece>`] for
  /// determining whether a piece is present on the board.
  pub board: [Option<Piece>; BOARD_SQUARES],
}

impl Default for Board {
  fn default() -> Self {
    Self {
      pieces: [0u64; Piece::COUNT],
      board: [None; BOARD_SQUARES],
    }
  }
}

impl Board {
  /// Create a new blank [Board].
  pub fn new() -> Self {
    Self::default()
  }
}

impl Display for Board {
  fn fmt(&self, fmt: &mut Formatter<'_>) -> fmt::Result {
    fmt.write_str(" ")?;

    for i in 0..(BOARD_FILES) {
      fmt.write_char((b'a' + i as u8) as char)?;
      fmt.write_char(' ')?;
    }
    writeln!(fmt)?;

    for i in (0..(BOARD_FILES)).rev() {
      write!(fmt, "{}", i + 1)?;
      for item in self.board.iter().skip(i).step_by(BOARD_RANKS) {
        match item {
          Some(piece) => write!(fmt, "{piece} "),
          None => write!(fmt, ". "),
        }?;
      }
      writeln!(fmt)?;
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use crate::{Board, Piece::WhitePawn, Square::*};

  #[test]
  pub fn display_board() {
    let mut board = Board::new();
    board.set_piece(WhitePawn, A5);
    println!("{}", board);
  }
}
