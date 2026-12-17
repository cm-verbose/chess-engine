#![allow(clippy::module_inception)]
#![forbid(clippy::perf)]

pub mod square;
pub use square::square::Square;

pub mod board;
pub use board::board::Board;

pub mod piece;
pub use piece::piece::Piece;
