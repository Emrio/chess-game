use std::{
    fmt::{Display, Write},
    str::FromStr,
};

use crate::position::Direction;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Player {
    White,
    Black,
}

impl Player {
    pub(crate) fn opposite(self) -> Self {
        match self {
            Player::White => Player::Black,
            Player::Black => Player::White,
        }
    }

    pub(crate) fn move_direction(self) -> Direction {
        match self {
            Player::White => Direction::North,
            Player::Black => Direction::South,
        }
    }
}

impl Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Player::White => f.write_str("White"),
            Player::Black => f.write_str("Black"),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Piece {
    Pawn, // TODO: en-passant
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy)]
pub struct BoardPiece(pub(crate) Piece, pub(crate) Player);

#[derive(Debug)]
pub struct UnsupportedBoardPieceInput;

impl FromStr for BoardPiece {
    type Err = UnsupportedBoardPieceInput;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "R" => Self(Piece::Rook, Player::White),
            "N" => Self(Piece::Knight, Player::White),
            "B" => Self(Piece::Bishop, Player::White),
            "Q" => Self(Piece::Queen, Player::White),
            "K" => Self(Piece::King, Player::White),
            "P" => Self(Piece::Pawn, Player::White),

            "r" => Self(Piece::Rook, Player::Black),
            "n" => Self(Piece::Knight, Player::Black),
            "b" => Self(Piece::Bishop, Player::Black),
            "q" => Self(Piece::Queen, Player::Black),
            "k" => Self(Piece::King, Player::Black),
            "p" => Self(Piece::Pawn, Player::Black),

            _ => Err(UnsupportedBoardPieceInput)?,
        })
    }
}

impl From<&str> for BoardPiece {
    fn from(value: &str) -> Self {
        value.parse().unwrap()
    }
}

impl Display for BoardPiece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self(Piece::Rook, Player::White) => f.write_char('R'),
            Self(Piece::Knight, Player::White) => f.write_char('N'),
            Self(Piece::Bishop, Player::White) => f.write_char('B'),
            Self(Piece::Queen, Player::White) => f.write_char('Q'),
            Self(Piece::King, Player::White) => f.write_char('K'),
            Self(Piece::Pawn, Player::White) => f.write_char('P'),

            Self(Piece::Rook, Player::Black) => f.write_char('r'),
            Self(Piece::Knight, Player::Black) => f.write_char('n'),
            Self(Piece::Bishop, Player::Black) => f.write_char('b'),
            Self(Piece::Queen, Player::Black) => f.write_char('q'),
            Self(Piece::King, Player::Black) => f.write_char('k'),
            Self(Piece::Pawn, Player::Black) => f.write_char('p'),
        }
    }
}
