use crate::{
    Player,
    piece::{BoardPiece, Piece},
    position::{Direction, Move, Position},
};

pub struct Chess {
    pub(crate) player: Player,
    board: [[Option<BoardPiece>; 8]; 8],
    white_can_castle: bool, // TODO:
    black_can_castle: bool, // TODO:
}

// TODO: 50-move rule
impl Chess {
    pub(crate) fn place(&mut self, piece: impl Into<BoardPiece>, position: impl Into<Position>) {
        let pos = self.get_piece_mut(position.into());
        *pos = Some(piece.into());
    }

    pub(crate) fn clear_board(&mut self) {
        self.board = [[None; 8]; 8];
    }

    pub(crate) fn set_default_disposition(&mut self) {
        self.clear_board();
        // black back
        self.place("r", "a8");
        self.place("n", "b8");
        self.place("b", "c8");
        self.place("q", "d8");
        self.place("k", "e8");
        self.place("b", "f8");
        self.place("n", "g8");
        self.place("r", "h8");
        // black pawns
        self.place("p", "a7");
        self.place("p", "b7");
        self.place("p", "c7");
        self.place("p", "d7");
        self.place("p", "e7");
        self.place("p", "f7");
        self.place("p", "g7");
        self.place("p", "h7");
        // white pawns
        self.place("P", "a2");
        self.place("P", "b2");
        self.place("P", "c2");
        self.place("P", "d2");
        self.place("P", "e2");
        self.place("P", "f2");
        self.place("P", "g2");
        self.place("P", "h2");
        // white back
        self.place("R", "a1");
        self.place("N", "b1");
        self.place("B", "c1");
        self.place("Q", "d1");
        self.place("K", "e1");
        self.place("B", "f1");
        self.place("N", "g1");
        self.place("R", "h1");
    }

    pub fn new() -> Self {
        let mut chess = Self {
            player: Player::White,
            board: [[None; 8]; 8],
            white_can_castle: true,
            black_can_castle: true,
        };
        chess.new_game();
        chess
    }

    /// Start a new game (white to move).
    pub fn new_game(&mut self) {
        self.player = Player::White;
        self.set_default_disposition();
        self.white_can_castle = true;
        self.black_can_castle = true;
    }

    /// Attempt a move in UCI notation (e.g. "e2e4", "e1g1", "e7e8q").
    /// Returns "OK", "ILLEGAL", "CHECKMATE", "STALEMATE", or "DRAW".
    pub fn make_move(&mut self, uci: &str) -> String {
        let Ok(Move {
            from,
            to,
            pawn_upgrade,
        }) = uci.parse()
        else {
            return "ILLEGAL".into();
        };

        if !self.get_moves(from).contains(&to) {
            return "ILLEGAL".into();
        }

        match self.get_piece_mut(from).take() {
            None => unreachable!(),
            Some(BoardPiece(Piece::Pawn, player)) if to.file.is_promotion_file(player) => {
                *self.get_piece_mut(to) = Some(BoardPiece(pawn_upgrade.to_piece(), player))
            }
            piece => *self.get_piece_mut(to) = piece,
        }

        self.player = self.player.opposite();

        "OK".into()
    }

    /// Print the board: rank 8 at top, files a-h left to right.
    /// Uppercase = white, lowercase = black, '.' = empty.
    /// Returns an 8-line string (each line ends with '\n').
    pub fn print_board(&self) -> String {
        self.board
            .map(|row| {
                row.map(|cell| {
                    cell.and_then(|piece| Some(piece.to_string()))
                        .unwrap_or(".".into())
                })
                .join("")
            })
            .join("\n")
    }

    pub fn print_board_fancy(&self) -> String {
        self.board
            .iter()
            .enumerate()
            .map(|(index, row)| {
                (8 - index).to_string()
                    + " "
                    + &row
                        .map(|cell| {
                            cell.and_then(|piece| Some(piece.to_string()))
                                .unwrap_or(".".into())
                        })
                        .join("")
            })
            .collect::<Vec<String>>()
            .join("\n")
            + "\n\n  abcdefgh\n\n"
            + &format!("{} to play.", self.player)
    }

    fn get_piece(&self, position: Position) -> Option<BoardPiece> {
        self.board[position.file.to_index()][position.rank.to_index()]
    }

    fn get_piece_mut(&mut self, position: Position) -> &mut Option<BoardPiece> {
        &mut self.board.as_mut_slice()[position.file.to_index()][position.rank.to_index()]
    }

    fn is_free(&self, position: Position) -> bool {
        self.get_piece(position).is_none()
    }

    // fn is_takeable(&self, position: Position, me: Player) -> bool {
    //     let Some(BoardPiece(_, player)) = self.get_piece(position) else {
    //         return false;
    //     };

    //     player == me.opposite()
    // }

    fn is_free_or_takeable(&self, position: Position) -> bool {
        match self.get_piece(position) {
            Some(BoardPiece(_, player)) => player == self.player.opposite(),
            None => true,
        }
    }

    fn get_straight_line_moves(&self, source: Position, direction: Direction) -> Vec<Position> {
        let mut next = source.neighbour(direction);

        let mut result = vec![];

        while let Some(position) = next
            && (self.is_free_or_takeable(position))
        {
            result.push(position);

            if !self.is_free(position) {
                break;
            }

            next = position.neighbour(direction);
        }

        result
    }

    // TODO: move leaving my king in check
    pub(crate) fn get_moves(&self, position: Position) -> Vec<Position> {
        match self.get_piece(position) {
            None => vec![],
            Some(BoardPiece(_, player)) if player != self.player => vec![],
            // TODO: en passant
            Some(BoardPiece(Piece::Pawn, Player::White)) => {
                match position.neighbour(Direction::North) {
                    Some(north) if self.is_free(north) => {
                        if let Some(north2) = north.neighbour(Direction::North)
                            && self.is_free(north2)
                            && position.file.is_white_pawn_file()
                        {
                            return vec![north, north2];
                        }
                        vec![north]
                    }
                    Some(_) | None => vec![],
                }
            }
            Some(BoardPiece(Piece::Pawn, Player::Black)) => {
                match position.neighbour(Direction::South) {
                    Some(south) if self.is_free(south) => {
                        if let Some(south2) = south.neighbour(Direction::South)
                            && self.is_free(south2)
                            && position.file.is_black_pawn_file()
                        {
                            return vec![south, south2];
                        }
                        vec![south]
                    }
                    Some(_) | None => vec![],
                }
            }
            Some(BoardPiece(Piece::Rook, _)) => [
                self.get_straight_line_moves(position, Direction::North),
                self.get_straight_line_moves(position, Direction::South),
                self.get_straight_line_moves(position, Direction::East),
                self.get_straight_line_moves(position, Direction::West),
            ]
            .concat(),
            Some(BoardPiece(Piece::Bishop, _)) => [
                self.get_straight_line_moves(position, Direction::NorthEast),
                self.get_straight_line_moves(position, Direction::NorthWest),
                self.get_straight_line_moves(position, Direction::SouthEast),
                self.get_straight_line_moves(position, Direction::SouthWest),
            ]
            .concat(),
            Some(BoardPiece(Piece::Queen, _)) => [
                self.get_straight_line_moves(position, Direction::North),
                self.get_straight_line_moves(position, Direction::South),
                self.get_straight_line_moves(position, Direction::East),
                self.get_straight_line_moves(position, Direction::West),
                self.get_straight_line_moves(position, Direction::NorthEast),
                self.get_straight_line_moves(position, Direction::NorthWest),
                self.get_straight_line_moves(position, Direction::SouthEast),
                self.get_straight_line_moves(position, Direction::SouthWest),
            ]
            .concat(),
            // TODO: castle
            Some(BoardPiece(Piece::King, _)) => position
                .neighbours()
                .filter(|pos| self.is_free_or_takeable(*pos))
                .collect(),
            Some(BoardPiece(Piece::Knight, _)) => position
                .knight_positions()
                .filter(|pos| self.is_free_or_takeable(*pos))
                .collect(),
        }
    }

    /// Return legal destination squares for the piece at sq (e.g. "e2"),
    /// space-separated and sorted. Empty string if no legal moves.
    pub fn moves(&mut self, sq: &str) -> String {
        let Ok(position) = sq.parse() else {
            return String::new();
        };

        let mut available_positions = self
            .get_moves(position)
            .iter()
            .map(|pos| pos.to_string())
            .collect::<Vec<String>>();

        available_positions.sort();

        available_positions.join(" ")
    }

    /// Return current game status: WHITE_TO_MOVE, BLACK_TO_MOVE, CHECK,
    /// CHECKMATE, STALEMATE, or DRAW.
    pub fn status(&mut self) -> String {
        todo!()
    }

    /// Return move history, one UCI move per line.
    pub fn history(&self) -> String {
        todo!()
    }
}
