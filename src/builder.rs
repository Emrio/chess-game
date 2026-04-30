use crate::{Chess, Player, piece::BoardPiece, position::Position};

pub struct ChessBuilder {
    game: Chess,
}

impl ChessBuilder {
    pub fn new() -> Self {
        let mut game = Chess::new();
        game.clear_board();

        Self { game }
    }

    pub fn clear_board(mut self) -> Self {
        self.game.clear_board();
        self
    }

    pub fn default_disposition(mut self) -> Self {
        self.game.set_default_disposition();
        self
    }

    pub fn place(mut self, piece: impl Into<BoardPiece>, position: impl Into<Position>) -> Self {
        self.game.place(piece, position);
        self
    }

    pub fn set_player(mut self, player: Player) -> Self {
        self.game.player = player;
        self
    }

    pub fn build(self) -> Chess {
        self.game
    }
}
