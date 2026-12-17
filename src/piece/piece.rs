use std::fmt::{self, Display, Formatter, Write};
use strum::EnumCount;

/// Starting offset of the white king for Unicode display.
const UNICODE_KING_START: u32 = '♔' as u32;

/// Representation of a piece. **Enum member definition order is important**
/// in the enum as for displaying it. The Unicode character for the white king
/// starts at `U+2654` with every other piece subsequently following it in the
/// order it is defined within this enum.
#[repr(u8)]
#[derive(EnumCount, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
  WhiteKing,
  WhiteQueen,
  WhiteRook,
  WhiteBishop,
  WhiteKnight,
  WhitePawn,
  BlackKing,
  BlackQueen,
  BlackRook,
  BlackBishop,
  BlackKnight,
  BlackPawn,
}

impl Display for Piece {
  fn fmt(&self, fmt: &mut Formatter<'_>) -> fmt::Result {
    match char::from_u32(UNICODE_KING_START + (*self as u32)) {
      Some(symbol) => fmt.write_char(symbol),
      _ => unreachable!(),
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::Piece::{self, *};
  use strum::EnumCount;

  #[test]
  fn test_piece_display() {
    let piece_pairs: [(Piece, char); Piece::COUNT] = [
      (WhiteKing, '♔'),
      (WhiteQueen, '♕'),
      (WhiteRook, '♖'),
      (WhiteBishop, '♗'),
      (WhiteKnight, '♘'),
      (WhitePawn, '♙'),
      (BlackKing, '♚'),
      (BlackQueen, '♛'),
      (BlackRook, '♜'),
      (BlackBishop, '♝'),
      (BlackKnight, '♞'),
      (BlackPawn, '♟'),
    ];

    for (piece, piece_char) in piece_pairs {
      assert_eq!(piece.to_string(), String::from(piece_char))
    }
  }
}
