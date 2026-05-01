use std::{fmt::Display, str::FromStr};

use crate::{Player, piece::Piece};

#[derive(Debug, PartialEq, Eq)]
pub enum MoveParseFailure {
    RankOutOfRange,
    FileOutOfRange,
    InputTooShort,
    FileNotADigit,
    UnknownPawnUpgrade,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]

pub(crate) struct Rank(u8);

impl Rank {
    pub(crate) fn to_index(&self) -> usize {
        self.0 as usize
    }

    fn west(self) -> Option<Self> {
        Some(Self(self.0.checked_sub(1)?))
    }

    fn east(self) -> Option<Self> {
        if self.0 < 7 {
            Some(Self(self.0 + 1))
        } else {
            None
        }
    }
}

impl FromStr for Rank {
    type Err = MoveParseFailure;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.chars().nth(0) {
            Some('a') => Self(0),
            Some('b') => Self(1),
            Some('c') => Self(2),
            Some('d') => Self(3),
            Some('e') => Self(4),
            Some('f') => Self(5),
            Some('g') => Self(6),
            Some('h') => Self(7),
            _ => Err(MoveParseFailure::RankOutOfRange)?,
        })
    }
}

impl Display for Rank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            0 => f.write_str("a"),
            1 => f.write_str("b"),
            2 => f.write_str("c"),
            3 => f.write_str("d"),
            4 => f.write_str("e"),
            5 => f.write_str("f"),
            6 => f.write_str("g"),
            7 => f.write_str("h"),
            _ => Err(std::fmt::Error),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]

pub(crate) struct File(u32);

impl File {
    pub(crate) fn to_index(&self) -> usize {
        self.0 as usize
    }

    fn north(self) -> Option<Self> {
        Some(Self(self.0.checked_sub(1)?))
    }

    fn south(self) -> Option<Self> {
        if self.0 < 7 {
            Some(Self(self.0 + 1))
        } else {
            None
        }
    }

    pub(crate) fn is_pawn_file(self, player: Player) -> bool {
        match player {
            Player::White => self.0 == 6,
            Player::Black => self.0 == 1,
        }
    }

    pub(crate) fn is_promotion_file(self, player: Player) -> bool {
        match player {
            Player::White => self.0 == 0,
            Player::Black => self.0 == 7,
        }
    }
}

impl FromStr for File {
    type Err = MoveParseFailure;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digit = s
            .chars()
            .nth(0)
            .ok_or(MoveParseFailure::InputTooShort)?
            .to_digit(10)
            .ok_or(MoveParseFailure::FileNotADigit)?;

        if digit < 1 || digit > 8 {
            Err(MoveParseFailure::FileOutOfRange)?
        }

        Ok(Self(8 - digit))
    }
}

impl Display for File {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", 8 - self.0))
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Direction {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]

pub struct Position {
    pub(crate) rank: Rank,
    pub(crate) file: File,
}

impl Position {
    pub(crate) fn from(rank: Rank, file: File) -> Self {
        Self { rank, file }
    }

    pub(crate) fn neighbour(self, direction: Direction) -> Option<Self> {
        let Self { rank, file } = self;
        Some(match direction {
            Direction::North => Self::from(rank, file.north()?),
            Direction::NorthEast => Self::from(rank.east()?, file.north()?),
            Direction::East => Self::from(rank.east()?, file),
            Direction::SouthEast => Self::from(rank.east()?, file.south()?),
            Direction::South => Self::from(rank, file.south()?),
            Direction::SouthWest => Self::from(rank.west()?, file.south()?),
            Direction::West => Self::from(rank.west()?, file),
            Direction::NorthWest => Self::from(rank.west()?, file),
        })
    }

    pub(crate) fn from_path(self, path: &[Direction]) -> Option<Self> {
        path.iter().fold(Some(self), |cur, next_direction| {
            cur.and_then(|pos| pos.neighbour(*next_direction))
        })
    }

    pub(crate) fn neighbours(self) -> impl Iterator<Item = Self> {
        [
            self.neighbour(Direction::North),
            self.neighbour(Direction::NorthEast),
            self.neighbour(Direction::East),
            self.neighbour(Direction::SouthEast),
            self.neighbour(Direction::South),
            self.neighbour(Direction::SouthWest),
            self.neighbour(Direction::West),
            self.neighbour(Direction::NorthWest),
        ]
        .into_iter()
        .flatten()
        .into_iter()
    }

    pub(crate) fn knight_positions(self) -> impl Iterator<Item = Self> {
        [
            self.from_path(&[Direction::North, Direction::North, Direction::East]),
            self.from_path(&[Direction::North, Direction::North, Direction::West]),
            self.from_path(&[Direction::South, Direction::South, Direction::East]),
            self.from_path(&[Direction::South, Direction::South, Direction::West]),
            self.from_path(&[Direction::East, Direction::East, Direction::North]),
            self.from_path(&[Direction::East, Direction::East, Direction::South]),
            self.from_path(&[Direction::West, Direction::West, Direction::North]),
            self.from_path(&[Direction::West, Direction::West, Direction::South]),
        ]
        .into_iter()
        .flatten()
        .into_iter()
    }
}

impl FromStr for Position {
    type Err = MoveParseFailure;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rank = s.parse()?;
        let file = s[1..].parse()?;
        Ok(Self { rank, file })
    }
}

impl From<&str> for Position {
    fn from(value: &str) -> Self {
        value.parse().unwrap()
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.rank.fmt(f)?;
        self.file.fmt(f)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PawnUpgrade {
    Bishop,
    Knight,
    Rook,
    Queen,
}

impl PawnUpgrade {
    pub(crate) fn to_piece(self) -> Piece {
        match self {
            PawnUpgrade::Bishop => Piece::Bishop,
            PawnUpgrade::Knight => Piece::Knight,
            PawnUpgrade::Rook => Piece::Rook,
            PawnUpgrade::Queen => Piece::Queen,
        }
    }
}

impl FromStr for PawnUpgrade {
    type Err = MoveParseFailure;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "" | "q" => PawnUpgrade::Queen,
            "r" => PawnUpgrade::Rook,
            "n" => PawnUpgrade::Knight,
            "b" => PawnUpgrade::Bishop,
            _ => Err(MoveParseFailure::UnknownPawnUpgrade)?,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Move {
    pub(crate) from: Position,
    pub(crate) to: Position,
    pub(crate) pawn_upgrade: PawnUpgrade,
}

impl FromStr for Move {
    type Err = MoveParseFailure;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() < 4 {
            Err(MoveParseFailure::InputTooShort)?
        }

        Ok(Self {
            from: s[0..2].parse()?,
            to: s[2..4].parse()?,
            pawn_upgrade: s[4..].parse()?,
        })
    }
}
